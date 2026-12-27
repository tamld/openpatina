//! Scores records that are stored but not indexed yet, with the statistics of
//! the index, so that both kinds of hits can be ranked in one list.

use std::collections::HashMap;

use tantivy::Searcher;
use tantivy::query::Bm25StatisticsProvider;
use tantivy::schema::{Field, Term};

use crate::Result;
use crate::index::analyze;
use crate::record::{Record, Scope};

const K1: f32 = 1.2;
const B: f32 = 0.75;

/// One query word in one field: its weight, and the average length of that field.
struct Weight {
    word: usize,
    field: usize,
    idf: f32,
}

pub struct TailScorer {
    words: Vec<String>,
    weights: Vec<Weight>,
    average: [f32; 3],
    boosts: [f32; 3],
}

impl TailScorer {
    /// `fields` are title, tags and body with their boosts.
    pub fn new(searcher: &Searcher, words: Vec<String>, fields: [(Field, f32); 3]) -> Result<Self> {
        let docs = searcher.total_num_docs()?;
        let mut average = [0.0; 3];
        let mut weights = Vec::new();
        for (i, (field, _)) in fields.iter().enumerate() {
            average[i] = searcher.total_num_tokens(*field)? as f32 / docs.max(1) as f32;
            for (word, text) in words.iter().enumerate() {
                let with = searcher.doc_freq(&Term::from_field_text(*field, text))? as f32;
                let idf = (1.0 + (docs as f32 - with + 0.5).max(0.5) / (with + 0.5)).ln();
                weights.push(Weight { word, field: i, idf });
            }
        }
        Ok(Self { words, weights, average, boosts: fields.map(|f| f.1) })
    }

    /// BM25 score, or `None` when no word matches or the record is out of scope.
    pub fn score(&self, r: &Record, scope: &Scope) -> Option<f32> {
        if !in_scope(r, scope) {
            return None;
        }
        let mut length = [0f32; 3];
        let mut found: HashMap<(usize, usize), f32> = HashMap::new();
        for (field, text) in [r.title.as_str(), &r.tags.join(" "), &r.body].into_iter().enumerate() {
            analyze(text, |token| {
                length[field] += 1.0;
                if let Some(word) = self.words.iter().position(|w| w == token) {
                    *found.entry((word, field)).or_default() += 1.0;
                }
            });
        }
        let score: f32 = self
            .weights
            .iter()
            .filter_map(|w| {
                let tf = *found.get(&(w.word, w.field))?;
                let relative = if self.average[w.field] > 0.0 { length[w.field] / self.average[w.field] } else { 1.0 };
                Some(self.boosts[w.field] * w.idf * tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * relative)))
            })
            .sum();
        (score > 0.0).then_some(score)
    }
}

fn in_scope(r: &Record, s: &Scope) -> bool {
    [(&s.kind, &r.kind), (&s.project, &r.project), (&s.host, &r.host), (&s.task, &r.task), (&s.status, &r.status)]
        .iter()
        .all(|(want, have)| want.is_empty() || want == have)
}
