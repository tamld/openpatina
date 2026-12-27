//! Tantivy index: fast, and always possible to rebuild from the store.
//!
//! The last indexed `seq` is saved inside the index commit itself, so index and
//! position can never disagree, also after a crash.

use std::cell::RefCell;
use std::path::Path;

use tantivy::collector::TopDocs;
use tantivy::directory::error::LockError;
use tantivy::query::{BooleanQuery, BoostQuery, ConstScoreQuery, Occur, Query, TermQuery};
use tantivy::schema::{
    FAST, Field, INDEXED, IndexRecordOption, STRING, Schema, TextFieldIndexing, TextOptions,
};
use tantivy::tokenizer::{
    AsciiFoldingFilter, Language, LowerCaser, RemoveLongFilter, SimpleTokenizer, Stemmer, TextAnalyzer, TokenStream,
};
use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument, TantivyError, Term};

use crate::Result;
use crate::record::Scope;
use crate::store::Store;
use crate::stopwords::is_stopword;
use crate::tail::TailScorer;

const ANALYZER: &str = "recall";
/// More rows than this in one catch-up is a bulk load and gets all cores.
const BULK: i64 = 20_000;
/// Short-lived processes stop merges when they exit, so merge at the latest here.
const MAX_SEGMENTS: usize = 12;

#[derive(Clone, Copy)]
struct Fields {
    seq: Field, id: Field, title: Field, tags: Field, body: Field,
    kind: Field, project: Field, host: Field, task: Field, status: Field,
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
    pub fn open(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir)?;
        let text = TextOptions::default().set_indexing_options(
            TextFieldIndexing::default().set_tokenizer(ANALYZER).set_index_option(IndexRecordOption::WithFreqs),
        );
        let mut b = Schema::builder();
        let f = Fields {
            seq: b.add_u64_field("seq", FAST | INDEXED),
            id: b.add_text_field("id", STRING),
            title: b.add_text_field("title", text.clone()),
            tags: b.add_text_field("tags", text.clone()),
            body: b.add_text_field("body", text),
            kind: b.add_text_field("kind", STRING),
            project: b.add_text_field("project", STRING),
            host: b.add_text_field("host", STRING),
            task: b.add_text_field("task", STRING),
            status: b.add_text_field("status", STRING),
        };
        let index = Index::open_or_create(tantivy::directory::MmapDirectory::open(dir)?, b.build())?;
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

    fn doc(&self, row: &crate::store::Row1) -> TantivyDocument {
        let (f, r) = (&self.f, &row.record);
        let mut d = TantivyDocument::new();
        d.add_u64(f.seq, row.seq as u64);
        for (field, value) in [
            (f.id, &r.id), (f.title, &r.title), (f.body, &r.body), (f.kind, &r.kind), (f.project, &r.project),
            (f.host, &r.host), (f.task, &r.task), (f.status, &r.status), (f.tags, &r.tags.join(" ")),
        ] {
            if !value.is_empty() {
                d.add_text(field, value);
            }
        }
        d
    }

    /// Title, tags and body, with how much a match in each one counts.
    fn weighted(&self) -> [(Field, f32); 3] {
        [(self.f.title, 3.0), (self.f.tags, 2.0), (self.f.body, 1.0)]
    }

    /// Scores records that are not in the index yet, for the same words.
    pub fn tail_scorer(&self, terms: Vec<String>) -> Result<TailScorer> {
        TailScorer::new(&self.reader.searcher(), terms, self.weighted())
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
        let mut any: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        for t in terms {
            for (field, boost) in self.weighted() {
                let q = TermQuery::new(Term::from_field_text(field, t), IndexRecordOption::WithFreqs);
                any.push((Occur::Should, Box::new(BoostQuery::new(Box::new(q), boost))));
            }
        }
        let mut all: Vec<(Occur, Box<dyn Query>)> = vec![(Occur::Must, Box::new(BooleanQuery::new(any)))];
        for (field, value) in [
            (self.f.kind, &scope.kind), (self.f.project, &scope.project), (self.f.host, &scope.host),
            (self.f.task, &scope.task), (self.f.status, &scope.status),
        ] {
            if !value.is_empty() {
                let q = TermQuery::new(Term::from_field_text(field, value), IndexRecordOption::Basic);
                all.push((Occur::Must, Box::new(ConstScoreQuery::new(Box::new(q), 0.0))));
            }
        }
        let searcher = self.reader.searcher();
        let top = searcher.search(&BooleanQuery::new(all), &TopDocs::with_limit(limit).order_by_score())?;
        top.into_iter()
            .map(|(score, at)| {
                let seq = searcher.segment_reader(at.segment_ord).fast_fields().u64("seq")?.first(at.doc_id);
                Ok(Hit { seq: seq.unwrap_or(0) as i64, score })
            })
            .collect()
    }
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

/// Lower case, no accents (so Vietnamese matches with and without marks), English stems.
fn analyzer() -> TextAnalyzer {
    TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(60))
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .filter(Stemmer::new(Language::English))
        .build()
}

/// Call `f` for each normalized word of a text.
pub fn analyze(text: &str, mut f: impl FnMut(&str)) {
    thread_local!(static ANALYZER: RefCell<TextAnalyzer> = RefCell::new(analyzer()));
    ANALYZER.with_borrow_mut(|a| a.token_stream(text).process(&mut |t| f(&t.text)));
}

/// The distinct words of a question that are worth searching for.
pub fn terms(words: &str) -> Vec<String> {
    let kept: Vec<&str> = words.split_whitespace().filter(|w| !is_stopword(w)).collect();
    let mut out: Vec<String> = Vec::new();
    analyze(&kept.join(" "), |t| {
        if out.len() < 24 && !out.iter().any(|o| o == t) {
            out.push(t.to_owned());
        }
    });
    out
}
