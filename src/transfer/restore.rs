//! Check the input before creating a home. Merge without replacing a local record.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Seek};
use std::path::Path;

use rusqlite::{Transaction, TransactionBehavior};

use super::format;
use crate::Result;
use crate::engine::Engine;
use crate::fault::fault;
use crate::store::Store;
use crate::uses::Event;

#[derive(Default, serde::Serialize)]
pub struct Imported {
    pub added: usize,
    pub skipped: usize,
    pub uses: usize,
}

pub fn restore(home: &Path, file: &Path) -> Result<Imported> {
    let mut input = BufReader::new(File::open(file).map_err(|e| format!("{}: {e}", file.display()))?);
    format::read(&mut input, |_, _, _| Ok(()))?;
    input.rewind()?;
    let e = Engine::open(home)?;
    let report = merge(&e, input)?;
    if report.added > 0
        && let Err(err) = e.store.last_seq().and_then(|last| e.index_to(last))
    {
        eprintln!("import committed, run recall reindex to update search: {err}");
    }
    Ok(report)
}

fn merge(e: &Engine, input: BufReader<File>) -> Result<Imported> {
    let _lock = e.exclusive()?;
    let store = &e.store;
    let tx = Transaction::new_unchecked(&store.db, TransactionBehavior::Immediate)?;
    let mut report = Imported::default();
    let mut conflicts = Vec::new();
    format::read(input, |id, record, events| {
        match (store.by_id(id)?, record) {
            (Some(old), Some(r)) if &old == r => report.skipped += 1,
            (Some(_), _) => {
                conflicts.push(format!("{id:?}"));
                return Ok(());
            }
            (None, Some(r)) => {
                Store::write(&tx, std::slice::from_ref(r))?;
                if !r.source.is_empty() {
                    tx.execute("INSERT INTO detached VALUES (?1)", [id])?;
                }
                report.added += 1;
            }
            (None, None) => {}
        }
        report.uses += merge_uses(store, id, events)?;
        Ok(())
    })?;
    if !conflicts.is_empty() {
        let ids = conflicts.join(", ");
        return Err(fault(
            "conflict",
            format!("conflict for {ids}, nothing imported. Compare with recall get or use an empty --home"),
        ));
    }
    tx.commit()?;
    Ok(report)
}

/// Match each stored occurrence at most once. Two identical reports can both be real.
fn merge_uses(store: &Store, id: &str, incoming: &[Event]) -> Result<usize> {
    if incoming.is_empty() {
        return Ok(0);
    }
    let mut known = HashMap::new();
    for event in store.history(id)? {
        *known.entry(event).or_insert(0) += 1;
    }
    let mut added = 0;
    for event in incoming {
        if let Some(n) = known.get_mut(event).filter(|n| **n > 0) {
            *n -= 1;
        } else {
            store.log_use(id, event)?;
            added += 1;
        }
    }
    Ok(added)
}
