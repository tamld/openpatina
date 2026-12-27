//! Tantivy index: fast, and always possible to rebuild from the store.
//!
//! The last indexed `seq` is saved inside the index commit itself, so index and
//! position can never disagree, also after a crash.

use std::path::Path;

use tantivy::collector::TopDocs;
use tantivy::directory::MmapDirectory;
use tantivy::directory::error::LockError;
use tantivy::query::{BooleanQuery, ConstScoreQuery, Occur, Query, TermQuery};
use tantivy::schema::{FAST, Field, INDEXED, IndexRecordOption, STRING, Schema, TextFieldIndexing, TextOptions};
use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument, TantivyError, Term};

use crate::Result;
use crate::read_only::ReadOnly;
use crate::record::{Record, Scope};
use crate::store::{Row1, Store};
use crate::tail::TailScorer;
use crate::words::analyzer;

const ANALYZER: &str = "recall";
/// Raise this when the fields or the word rules change; the index is then built again.
pub const FOLDER: &str = "index-1";
/// More rows than this in one catch-up is a bulk load and gets all cores.
const BULK: i64 = 20_000;
/// Short-lived processes stop merges when they exit, so merge at the latest here.
const MAX_SEGMENTS: usize = 12;

#[derive(Clone, Copy)]
struct Fields {
    seq: Field,
    id: Field,
    text: Field,
    kind: Field,
    project: Field,
    host: Field,
    task: Field,
    status: Field,
}

pub struct Search {
    index: Index,
    reader: IndexReader,
    f: Fields,
}

pub struct Hit {
    pub seq: i64,
    pub score: f32,
}

impl Search {
    pub fn open(dir: &Path, writable: bool) -> Result<Self> {
        let text = TextOptions::default().set_indexing_options(
            TextFieldIndexing::default().set_tokenizer(ANALYZER).set_index_option(IndexRecordOption::WithFreqs),
        );
        let mut b = Schema::builder();
        let f = Fields {
            seq: b.add_u64_field("seq", FAST | INDEXED),
            id: b.add_text_field("id", STRING),
            text: b.add_text_field("text", text),
            kind: b.add_text_field("kind", STRING),
            project: b.add_text_field("project", STRING),
            host: b.add_text_field("host", STRING),
            task: b.add_text_field("task", STRING),
            status: b.add_text_field("status", STRING),
        };
        let index = if writable {
            std::fs::create_dir_all(dir)?;
            Index::open_or_create(MmapDirectory::open(dir)?, b.build())?
        } else {
            let folder = || Ok::<_, crate::Error>(ReadOnly(MmapDirectory::open(dir)?));
            Index::open(folder()?).or_else(|_| Index::open(folder()?).map_err(crate::Error::from))?
        };
        index.tokenizers().register(ANALYZER, analyzer());
        let reader = index.reader_builder().reload_policy(ReloadPolicy::Manual).try_into()?;
        Ok(Self { index, reader, f })
    }

    /// The last `seq` in the committed index.
    pub fn position(&self) -> Result<i64> {
        Ok(self.index.load_metas()?.payload.and_then(|p| p.parse().ok()).unwrap_or(0))
    }

    /// Index every row the store has after our position. Returns false when
    /// another process is already doing it.
    pub fn catch_up(&self, store: &Store) -> Result<bool> {
        let behind = store.last_seq()? - self.position()?;
        let (threads, memory) = if behind > BULK { (cores().min(8), 100_000_000) } else { (1, 15_000_000) };
        let mut w: IndexWriter = match self.index.writer_with_num_threads(threads, memory * threads) {
            Ok(w) => w,
            Err(TantivyError::LockFailure(LockError::LockBusy, _)) => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        let start = self.position()?; // read again: it may have moved before we got the lock
        let mut last = start;
        store.each_after(start, |row| {
            last = row.seq;
            if start > 0 {
                w.delete_term(Term::from_field_text(self.f.id, &row.record.id));
            }
            if !row.deleted {
                w.add_document(self.doc(&row))?;
            }
            Ok(())
        })?;
        if last > start {
            let mut commit = w.prepare_commit()?;
            commit.set_payload(&last.to_string());
            commit.commit()?;
            if threads > 1 || self.index.searchable_segment_ids()?.len() > MAX_SEGMENTS {
                w.wait_merging_threads()?;
            }
        }
        Ok(true)
    }

    fn doc(&self, row: &Row1) -> TantivyDocument {
        let (f, r) = (&self.f, &row.record);
        let mut d = TantivyDocument::new();
        d.add_u64(f.seq, row.seq as u64);
        for (field, value) in [
            (f.id, &r.id),
            (f.text, &full_text(r)),
            (f.kind, &r.kind),
            (f.project, &r.project),
            (f.host, &r.host),
            (f.task, &r.task),
            (f.status, &r.status),
        ] {
            if !value.is_empty() {
                d.add_text(field, value);
            }
        }
        d
    }

    /// Scores records that are not in the index yet, for the same words.
    pub fn tail_scorer(&self, terms: Vec<String>) -> Result<TailScorer> {
        TailScorer::new(&self.reader.searcher(), terms, self.f.text)
    }

    /// Use the newest committed index from now on.
    pub fn reload(&self) -> Result<()> {
        Ok(self.reader.reload()?)
    }

    /// Best indexed records for the terms, inside the scope.
    pub fn search(&self, terms: &[String], scope: &Scope, limit: usize) -> Result<Vec<Hit>> {
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let any = terms.iter().map(|t| {
            let q = TermQuery::new(Term::from_field_text(self.f.text, t), IndexRecordOption::WithFreqs);
            (Occur::Should, Box::new(q) as Box<dyn Query>)
        });
        let mut query: Box<dyn Query> = Box::new(BooleanQuery::new(any.collect()));
        let mut limits: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        for (field, value) in [
            (self.f.kind, &scope.kind),
            (self.f.project, &scope.project),
            (self.f.host, &scope.host),
            (self.f.task, &scope.task),
            (self.f.status, &scope.status),
        ] {
            if !value.is_empty() {
                let q = TermQuery::new(Term::from_field_text(field, value), IndexRecordOption::Basic);
                limits.push((Occur::Must, Box::new(ConstScoreQuery::new(Box::new(q), 0.0))));
            }
        }
        // Without limits the plain word query stays on top: only then can the engine skip weak records.
        if !limits.is_empty() {
            limits.push((Occur::Must, query));
            query = Box::new(BooleanQuery::new(limits));
        }
        let searcher = self.reader.searcher();
        let top = searcher.search(&*query, &TopDocs::with_limit(limit).order_by_score())?;
        top.into_iter()
            .map(|(score, at)| {
                let seq = searcher.segment_reader(at.segment_ord).fast_fields().u64("seq")?.first(at.doc_id);
                Ok(Hit { seq: seq.unwrap_or(0) as i64, score })
            })
            .collect()
    }
}

/// One text per record. Repeating the title and the tags makes a match there count more,
/// and one field is faster to search than three.
pub fn full_text(r: &Record) -> String {
    let tags = r.tags.join(" ");
    format!("{0}\n{0}\n{0}\n{1}\n{1}\n{2}", r.title, tags, r.body)
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}
