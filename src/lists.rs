//! Questions to the store that are not searches.

use crate::Result;
use crate::record::Record;
use crate::store::{COLS, Store, read};

impl Store {
    pub fn count(&self) -> Result<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM records WHERE deleted = 0", [], |r| r.get(0))?)
    }

    /// A path from another machine is evidence only, even when it exists here.
    pub(crate) fn detached(&self, id: &str) -> Result<bool> {
        let sql = "SELECT EXISTS(SELECT 1 FROM detached WHERE id = ?1)";
        Ok(self.db.prepare_cached(sql)?.query_row([id], |r| r.get(0))?)
    }

    /// Id and source of the records whose source starts with `prefix`.
    pub fn sources(&self, prefix: &str) -> Result<Vec<(String, String)>> {
        let sql = "SELECT id, source FROM records WHERE deleted = 0 AND substr(source, 1, length(?1)) = ?1
                   AND id NOT IN (SELECT id FROM detached)";
        let mut st = self.db.prepare_cached(sql)?;
        Ok(st.query_map([prefix], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?)
    }

    /// All decisions of one project, newest first.
    pub fn decisions(&self, project: &str) -> Result<Vec<Record>> {
        // `kind = 'decision'` is written out so that SQLite can use the small index for it.
        let sql = format!(
            "SELECT {COLS} FROM records WHERE kind = 'decision' AND project = ?1 AND deleted = 0 ORDER BY seq DESC"
        );
        let mut st = self.db.prepare_cached(&sql)?;
        Ok(st.query_map([project], |r| Ok(read(r)?.record))?.collect::<rusqlite::Result<_>>()?)
    }

    /// Which values a scope field has. `field` is one of our own column names, never user text.
    pub fn values(&self, field: &'static str) -> Result<Vec<String>> {
        let sql = format!("SELECT DISTINCT {field} FROM records WHERE deleted = 0 AND {field} <> '' ORDER BY 1");
        Ok(self.db.prepare(&sql)?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }

    /// The decision that replaced this one.
    pub fn replaced_by(&self, id: &str) -> Result<Option<String>> {
        let sql = "SELECT src FROM links WHERE rel = 'supersedes' AND dst = ?1 LIMIT 1";
        Ok(self.db.prepare_cached(sql)?.query_map([id], |r| r.get(0))?.next().transpose()?)
    }
}
