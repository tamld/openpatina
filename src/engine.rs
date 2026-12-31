//! Store and index together. Many processes may use the same folder at once.
//!
//! There is no background service. A write goes to SQLite and is safe at once.
//! A read never waits for the index: it searches the index and also looks
//! through the few records that are newer than it. When enough of those have
//! collected, the next writer brings the index up to date.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::Result;
use crate::fault::fault;
use crate::index::{self, Search};
use crate::record::{DECISION, Record, Scope};
use crate::store::Store;
use crate::words::terms;

/// Unindexed records that every read may look through by itself.
const TAIL: i64 = 256;
/// The most a read looks through, for the case that a bulk load is running.
const TAIL_LIMIT: i64 = 4096;

/// Places in an answer that belong to decisions of the caller's project.
const OWN: usize = 2;
/// A process that hangs while it holds the lock must not make every other agent hang too.
const PATIENCE: Duration = Duration::from_secs(20);

pub struct Engine {
    dir: PathBuf,
    pub store: Store,
    pub search: Search,
}

pub struct Answer {
    /// Score and record, best first.
    pub hits: Vec<(f32, Record)>,
    /// Records this answer could not look at, because a bulk load is not indexed yet.
    pub behind: i64,
}

impl Engine {
    pub fn open(dir: &Path) -> Result<Self> {
        private_folder(dir)?;
        let store = Store::open(&dir.join("records.sqlite"))?;
        let search = Search::open(&dir.join(index::FOLDER), store.is_writable())?;
        Ok(Self { dir: dir.to_owned(), store, search })
    }

    /// For steps that look first and write later, or that change files next to the store.
    /// One process at a time; the system frees the lock when a process dies.
    pub fn exclusive(&self) -> Result<File> {
        self.store.must_be_writable()?;
        let lock = File::create(self.dir.join("change.lock"))?;
        let until = Instant::now() + PATIENCE;
        loop {
            match lock.try_lock() {
                Ok(()) => return Ok(lock),
                Err(TryLockError::Error(e)) => return Err(e.into()),
                Err(TryLockError::WouldBlock) if Instant::now() >= until => {
                    return Err(fault("busy", "another process is changing the memory; nothing was stored, try again"));
                }
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }

    /// Store records. They can be found as soon as this returns.
    pub fn put(&mut self, records: &[Record]) -> Result<()> {
        let last = self.store.put(records)?;
        self.index_to(last)
    }

    pub(crate) fn index_to(&self, last: i64) -> Result<()> {
        if last - self.search.position()? > TAIL {
            self.search.catch_up(&self.store)?; // false: another process is doing it
        }
        Ok(())
    }

    /// Index everything stored so far. Returns how many records are still missing after `wait`.
    pub fn refresh(&self, wait: Duration) -> Result<i64> {
        let target = self.store.last_seq()?;
        let start = Instant::now();
        loop {
            let behind = target - self.search.position()?;
            if behind <= 0 || start.elapsed() >= wait || !self.store.is_writable() {
                return Ok(behind.max(0));
            }
            if !self.search.catch_up(&self.store)? {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// Like `ask`, but the best decisions of the project the caller works in always have a place.
    /// In a large memory the notes of other projects would push them out.
    pub fn ask_from(&self, here: &str, words: &str, scope: &Scope, limit: usize) -> Result<Answer> {
        let mut all = self.ask(words, scope, limit)?;
        if here.is_empty() || !scope.project.is_empty() || !(scope.kind.is_empty() || scope.kind == DECISION) {
            return Ok(all);
        }
        let own = Scope { project: here.into(), kind: DECISION.into(), ..scope.clone() };
        let mut hits = self.ask(words, &own, OWN)?.hits;
        all.hits.retain(|a| hits.iter().all(|h| h.1.id != a.1.id));
        hits.append(&mut all.hits);
        hits.truncate(limit);
        hits.sort_by_key(|h| h.1.status == "superseded");
        Ok(Answer { hits, ..all })
    }

    /// Best records for the words, inside the scope.
    pub fn ask(&self, words: &str, scope: &Scope, limit: usize) -> Result<Answer> {
        let terms = terms(words);
        // Position first: the index can only be newer than this, so no record falls in between.
        let position = self.search.position()?;
        self.search.reload()?;
        let mut hits: Vec<(i64, f32, Record)> = Vec::new();
        for h in self.search.search(&terms, scope, limit * 2)? {
            // A record that was replaced or deleted since has no row with this seq any more.
            if let Some(r) = self.store.by_seq(h.seq)? {
                hits.push((h.seq, h.score, r));
            }
        }
        let scorer = self.search.tail_scorer(terms)?;
        let from = position.max(self.store.last_seq()? - TAIL_LIMIT);
        self.store.each_after(from, |row| {
            if !row.deleted
                && let Some(score) = scorer.score(&row.record, scope)
                && !hits.iter().any(|h| h.0 == row.seq)
            {
                hits.push((row.seq, score, row.record));
            }
            Ok(())
        })?;
        hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(&a.0)));
        hits.truncate(limit);
        for (_, _, r) in hits.iter_mut().filter(|h| h.0 > from) {
            r.links = self.store.links(&r.id)?; // the direct look at new records does not read them
        }
        // Only after the cut: a replaced decision that matches well must stay, it leads to the new one.
        hits.sort_by_key(|h| h.2.status == "superseded");
        Ok(Answer { hits: hits.into_iter().map(|(_, score, r)| (score, r)).collect(), behind: from - position })
    }
}

/// Records may hold internal details, so other users of the machine get no access.
pub(crate) fn private_folder(dir: &Path) -> Result<()> {
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
        #[cfg(unix)]
        std::fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    }
    Ok(())
}
