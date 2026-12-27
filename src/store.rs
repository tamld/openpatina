//! SQLite store: the durable copy of every record, and the links between them.
//!
//! Each write gets a new, growing `seq`. The search index remembers the last
//! `seq` it has seen, so it can always catch up and can be rebuilt from zero.

use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, TransactionBehavior, params};

use crate::Result;
use crate::read_only;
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
CREATE INDEX IF NOT EXISTS decisions ON records (project) WHERE kind = 'decision';
CREATE TABLE IF NOT EXISTS uses (day TEXT NOT NULL, id TEXT NOT NULL, effect TEXT NOT NULL, note TEXT NOT NULL, actor TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS uses_id ON uses (id);
";
pub(crate) const COLS: &str = "seq, id, kind, title, body, status, project, host, task, source, created, tags, deleted";

/// How long a write waits for the writes of other processes.
const WAIT: Duration = Duration::from_secs(15);

pub struct Store {
    pub(crate) db: Connection,
    writable: bool,
}

/// A stored row, as the index reads it.
pub struct Row1 {
    pub seq: i64,
    pub deleted: bool,
    pub record: Record,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if !read_only::is_writable(path) {
            return Ok(Self { db: read_only::sqlite(path)?, writable: false });
        }
        let db = Connection::open(path)?;
        db.busy_timeout(WAIT)?;
        // On first use several processes may switch the mode at once. SQLite does not
        // wait in that case, it fails, so we do the waiting.
        let start = Instant::now();
        while let Err(e) = db.pragma_update(None, "journal_mode", "WAL") {
            let busy = matches!(e.sqlite_error_code(), Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked));
            if !busy || start.elapsed() > WAIT {
                return Err(e.into());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        // FULL: a confirmed write survives a power cut, not only a crash.
        db.pragma_update(None, "synchronous", "FULL")?;
        db.execute_batch(SCHEMA)?;
        Ok(Self { db, writable: true })
    }

    pub fn is_writable(&self) -> bool {
        self.writable
    }

    pub(crate) fn must_be_writable(&self) -> Result<()> {
        if self.writable { Ok(()) } else { Err(read_only::HINT.into()) }
    }

    /// Insert or replace records in one transaction. Returns the last `seq`.
    pub fn put(&mut self, records: &[Record]) -> Result<i64> {
        self.must_be_writable()?;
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
                    r.id,
                    r.kind,
                    r.title,
                    r.body,
                    r.status,
                    r.project,
                    r.host,
                    r.task,
                    r.source,
                    r.created,
                    r.tags.join("\n")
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
        self.must_be_writable()?;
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

    /// Ids of the records that came from files whose path starts with `prefix`.
    pub fn ids_from(&self, prefix: &str) -> Result<Vec<String>> {
        let sql = "SELECT id FROM records WHERE deleted = 0 AND substr(source, 1, length(?1)) = ?1";
        let mut st = self.db.prepare_cached(sql)?;
        Ok(st.query_map([prefix], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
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
}

pub(crate) fn read(r: &Row) -> rusqlite::Result<Row1> {
    let tags: String = r.get(11)?;
    Ok(Row1 {
        seq: r.get(0)?,
        deleted: r.get(12)?,
        record: Record {
            id: r.get(1)?,
            kind: r.get(2)?,
            title: r.get(3)?,
            body: r.get(4)?,
            status: r.get(5)?,
            project: r.get(6)?,
            host: r.get(7)?,
            task: r.get(8)?,
            source: r.get(9)?,
            created: r.get(10)?,
            tags: tags.lines().map(str::to_owned).collect(),
            links: Vec::new(),
        },
    })
}
