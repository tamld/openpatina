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
}
