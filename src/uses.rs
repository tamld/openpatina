//! Reported uses of decisions: the proof that the memory helps.

use crate::Result;
use crate::store::Store;

impl Store {
    pub fn log_use(&self, day: &str, id: &str, effect: &str, note: &str, actor: &str) -> Result<()> {
        self.must_be_writable()?;
        self.db.execute("INSERT INTO uses VALUES (?1,?2,?3,?4,?5)", [day, id, effect, note, actor])?;
        Ok(())
    }

    /// How often recalled records changed or guided work.
    pub fn use_count(&self) -> Result<i64> {
        Ok(self.db.query_row("SELECT count(*) FROM uses", [], |r| r.get(0))?)
    }
}
