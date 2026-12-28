//! Follows links through the store.

use rusqlite::params;

use crate::Result;
use crate::store::Store;

/// One step of a trace: `depth` links away from the start.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Step {
    pub depth: i64,
    pub from: String,
    pub rel: String,
    pub to: String,
}

impl Store {
    /// Follow links from `id`: forward to what it rests on, or back to what rests on it.
    pub fn trace(&self, id: &str, back: bool, max_depth: i64) -> Result<Vec<Step>> {
        if max_depth < 1 {
            return Ok(Vec::new());
        }
        let (near, far) = if back { ("dst", "src") } else { ("src", "dst") };
        let sql = format!(
            "WITH RECURSIVE t(depth, src, rel, dst, node) AS (
               SELECT 1, src, rel, dst, {far} FROM links WHERE {near} = ?1
               UNION
               SELECT t.depth + 1, l.src, l.rel, l.dst, l.{far}
               FROM t JOIN links l ON l.{near} = t.node WHERE t.depth < ?2
             ) SELECT min(depth), src, rel, dst FROM t GROUP BY src, rel, dst ORDER BY 1, 2, 3, 4"
        );
        let mut st = self.db.prepare_cached(&sql)?;
        let steps = st.query_map(params![id, max_depth], |r| {
            Ok(Step { depth: r.get(0)?, from: r.get(1)?, rel: r.get(2)?, to: r.get(3)? })
        })?;
        Ok(steps.collect::<rusqlite::Result<_>>()?)
    }

    /// Decisions that `id` rests on, directly or through others, and that were replaced.
    /// The way up ends at a replaced one: what lies behind it is told where that one is read.
    pub fn lost_causes(&self, id: &str) -> Result<Vec<String>> {
        // UNION drops what was seen before, so a loop in files written by hand ends.
        let sql = "WITH RECURSIVE c(id, status) AS (
               SELECT ?1, 'active'
               UNION
               SELECT r.id, r.status FROM c
               JOIN links l ON l.src = c.id AND l.rel = 'because_of'
               JOIN records r ON r.id = l.dst AND r.deleted = 0
               WHERE c.status <> 'superseded'
             ) SELECT id FROM c WHERE status = 'superseded' ORDER BY id";
        let mut st = self.db.prepare_cached(sql)?;
        Ok(st.query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }
}
