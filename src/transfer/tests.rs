use super::*;
use crate::record::Record;
use crate::uses::Event;

// Remove a record through a second connection exactly when its line has been written.
// Without a snapshot its uses come back a second time in the history-only query.
struct RemoveAfterRecord {
    other: Store,
    lines: usize,
}

impl Write for RemoveAfterRecord {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes == b"\n" {
            self.lines += 1;
            if self.lines == 2 {
                assert!(self.other.delete("a").unwrap());
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn removal_between_queries_cannot_duplicate_history() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("records.sqlite");
    let mut db = Store::open(&path).unwrap();
    db.put(&[Record { id: "a".into(), title: "Tea".into(), kind: "knowledge".into(), ..Record::default() }]).unwrap();
    let event = Event { day: "2001-01-01".into(), effect: "worked".into(), note: "Hot".into(), actor: "t".into() };
    db.log_use("a", &event).unwrap();
    let out = RemoveAfterRecord { other: Store::open(&path).unwrap(), lines: 0 };
    let report = snapshot(&db, None, out).unwrap();
    assert_eq!(db.count().unwrap(), 0);
    assert_eq!((report.records, report.uses), (1, 1));
}
