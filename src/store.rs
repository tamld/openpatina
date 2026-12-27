//! SQLite store: the durable copy of every record, and the links between them.
//!
//! Each write gets a new, growing `seq`. The search index remembers the last
//! `seq` it has seen, so it can always catch up and can be rebuilt from zero.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use crate::Result;
use crate::record::{Link, Record};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS records (
  seq INTEGER PRIMARY KEY AUTOINCREMENT,
  id TEXT NOT NULL UNIQUE,
  kind TEXT NOT NULL, title TEXT NOT NULL, body TEXT NOT NULL,
  status TEXT NOT NULL, project TEXT NOT NULL, host TEXT NOT NULL, task TEXT NOT NULL,
  source TEXT NOT NULL, created TEXT NOT NULL, tags TEXT NOT NULL,
  deleted INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS links (
  src TEXT NOT NULL, rel TEXT NOT NULL, dst TEXT NOT NULL,
  PRIMARY KEY (src, rel, dst)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS links_dst ON links (dst);
CREATE INDEX IF NOT EXISTS records_project ON records (project);
";
const COLS: &str = "seq, id, kind, title, body, status, project, host, task, source, created, tags, deleted";

pub struct Store {
    db: Connection,
}

/// A stored row, as the index reads it.
pub struct Row1 {
    pub seq: i64,
    pub deleted: bool,
    pub record: Record,
}

/// One step of a trace: `depth` links away from the start.
#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub depth: i64,
    pub from: String,
    pub rel: String,
    pub to: String,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(15))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        // FULL: a confirmed write survives a power cut, not only a crash.
        db.pragma_update(None, "synchronous", "FULL")?;
        db.execute_batch(SCHEMA)?;
        Ok(Self { db })
    }

    /// Insert or replace records in one transaction. Returns the last `seq`.
    pub fn put(&mut self, records: &[Record]) -> Result<i64> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        {
            let mut ins = tx.prepare_cached(
                "INSERT OR REPLACE INTO records
                 (id, kind, title, body, status, project, host, task, source, created, tags)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            )?;
            let mut unlink = tx.prepare_cached("DELETE FROM links WHERE src = ?1")?;
            let mut link = tx.prepare_cached("INSERT OR IGNORE INTO links VALUES (?1,?2,?3)")?;
            for r in records {
                ins.execute(params![
                    r.id, r.kind, r.title, r.body, r.status, r.project, r.host, r.task, r.source,
                    r.created, r.tags.join("\n")
                ])?;
                unlink.execute([&r.id])?;
                for l in &r.links {
                    link.execute([&r.id, &l.rel, &l.to])?;
                }
            }
        }
        let seq = tx.last_insert_rowid();
        tx.commit()?;
        Ok(seq)
    }

    /// Mark a record as deleted; the row stays so the index can learn about it.
    pub fn delete(&mut self, id: &str) -> Result<bool> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "INSERT OR REPLACE INTO records
             (id, kind, title, body, status, project, host, task, source, created, tags, deleted)
             SELECT id, kind, '', '', '', '', '', '', '', created, '', 1 FROM records WHERE id = ?1 AND deleted = 0",
            [id],
        )?;
        tx.execute("DELETE FROM links WHERE src = ?1", [id])?;
        tx.commit()?;
        Ok(n > 0)
    }

    pub fn last_seq(&self) -> Result<i64> {
        Ok(self.db.query_row("SELECT coalesce(max(seq), 0) FROM records", [], |r| r.get(0))?)
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM records WHERE deleted = 0", [], |r| r.get(0))?)
    }

    /// Ids of a project whose source starts with `prefix`.
    pub fn ids_in(&self, project: &str, prefix: &str) -> Result<Vec<String>> {
        let sql = "SELECT id FROM records WHERE project = ?1 AND deleted = 0 AND substr(source, 1, length(?2)) = ?2";
        let mut st = self.db.prepare_cached(sql)?;
        Ok(st.query_map([project, prefix], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }

    /// Call `f` for every row after `seq`, in order.
    pub fn each_after(&self, seq: i64, mut f: impl FnMut(Row1) -> Result<()>) -> Result<()> {
        let mut st = self.db.prepare_cached(&format!("SELECT {COLS} FROM records WHERE seq > ?1 ORDER BY seq"))?;
        let mut rows = st.query([seq])?;
        while let Some(row) = rows.next()? {
            f(read(row)?)?;
        }
        Ok(())
    }

    pub fn by_seq(&self, seq: i64) -> Result<Option<Record>> {
        self.one("seq = ?1", seq)
    }

    pub fn by_id(&self, id: &str) -> Result<Option<Record>> {
        self.one("id = ?1", id)
    }

    fn one(&self, cond: &str, key: impl rusqlite::ToSql) -> Result<Option<Record>> {
        let sql = format!("SELECT {COLS} FROM records WHERE {cond} AND deleted = 0");
        let row = self.db.prepare_cached(&sql)?.query_row([key], read).optional()?;
        let Some(mut rec) = row.map(|r| r.record) else { return Ok(None) };
        let mut st = self.db.prepare_cached("SELECT rel, dst FROM links WHERE src = ?1")?;
        rec.links = st
            .query_map([&rec.id], |r| Ok(Link { rel: r.get(0)?, to: r.get(1)? }))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some(rec))
    }

    /// Follow links from `id`: forward to what it rests on, or back to what rests on it.
    pub fn trace(&self, id: &str, back: bool, max_depth: i64) -> Result<Vec<Step>> {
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

fn read(r: &Row) -> rusqlite::Result<Row1> {
    let tags: String = r.get(11)?;
    Ok(Row1 {
        seq: r.get(0)?,
        deleted: r.get(12)?,
        record: Record {
            id: r.get(1)?, kind: r.get(2)?, title: r.get(3)?, body: r.get(4)?, status: r.get(5)?,
            project: r.get(6)?, host: r.get(7)?, task: r.get(8)?, source: r.get(9)?, created: r.get(10)?,
            tags: tags.lines().map(str::to_owned).collect(),
            links: Vec::new(),
        },
    })
}
