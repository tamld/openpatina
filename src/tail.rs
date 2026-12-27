//! Scores records that are stored but not indexed yet, with the statistics of
//! the index, so that both kinds of hits can be ranked in one list.

use tantivy::Searcher;
use tantivy::query::Bm25StatisticsProvider;
use tantivy::schema::{Field, Term};

use crate::Result;
use crate::index::full_text;
use crate::record::{Record, Scope};
use crate::words::analyze;

const K1: f32 = 1.2;
const B: f32 = 0.75;

pub struct TailScorer {
    /// Query words with their weight: rare words count more.
    words: Vec<(String, f32)>,
    average_length: f32,
}

impl TailScorer {
    pub fn new(searcher: &Searcher, words: Vec<String>, field: Field) -> Result<Self> {
        let docs = searcher.total_num_docs()? as f32;
        let average_length = searcher.total_num_tokens(field)? as f32 / docs.max(1.0);
        let weigh = |word: String| {
            let with = searcher.doc_freq(&Term::from_field_text(field, &word))? as f32;
            let idf = (1.0 + (docs - with + 0.5).max(0.5) / (with + 0.5)).ln();
            Ok((word, idf))
        };
        Ok(Self { words: words.into_iter().map(weigh).collect::<Result<_>>()?, average_length })
    }

    /// BM25 score, or `None` when no word matches or the record is out of scope.
    pub fn score(&self, r: &Record, scope: &Scope) -> Option<f32> {
        if !in_scope(r, scope) {
            return None;
        }
        let mut length = 0.0;
        let mut found = vec![0f32; self.words.len()];
        analyze(&full_text(r), |token| {
            length += 1.0;
            if let Some(i) = self.words.iter().position(|(w, _)| w == token) {
                found[i] += 1.0;
            }
        });
        let relative = if self.average_length > 0.0 { length / self.average_length } else { 1.0 };
        let norm = K1 * (1.0 - B + B * relative);
        let score: f32 = found.iter().zip(&self.words).map(|(tf, (_, idf))| idf * tf * (K1 + 1.0) / (tf + norm)).sum();
        (score > 0.0).then_some(score)
    }
}

fn in_scope(r: &Record, s: &Scope) -> bool {
    [(&s.kind, &r.kind), (&s.project, &r.project), (&s.host, &r.host), (&s.task, &r.task), (&s.status, &r.status)]
        .iter()
        .all(|(want, have)| want.is_empty() || want == have)
}
