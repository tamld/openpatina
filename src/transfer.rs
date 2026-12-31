//! Export from SQLite. The search index can be behind and does not contain history.

mod format;
mod restore;
#[cfg(test)]
mod tests;

pub use restore::restore;

use std::io::{BufWriter, Write};
use std::path::Path;

use tempfile::NamedTempFile;

use crate::Result;
use crate::engine::private_folder;
use crate::store::{COLS, Store, read};
use format::{Line, VERSION};

#[derive(Default, serde::Serialize)]
pub struct Export {
    pub records: usize,
    pub uses: usize,
    pub outside: Vec<(String, String, String)>,
}

/// Finish the file on the same disk before making it visible, even with --force.
pub fn export(home: &Path, file: &Path, project: Option<&str>, force: bool) -> Result<Export> {
    private_folder(home)?;
    let parent = file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let root = home.canonicalize()?;
    let folder = parent.canonicalize()?;
    let name = file.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    if folder.starts_with(root.join(crate::index::FOLDER))
        || (folder == root && (name.starts_with("records.sqlite") || name == "change.lock"))
    {
        return Err("choose an export file separate from the store and index".into());
    }
    let store = Store::open(&home.join("records.sqlite"))?;
    let mut temp = NamedTempFile::new_in(parent)?;
    let summary = snapshot(&store, project, BufWriter::new(&mut temp))?;
    temp.as_file().sync_all()?;
    if force {
        temp.persist(file)?;
    } else if let Err(e) = temp.persist_noclobber(file) {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            return Err(format!("{} exists, choose another file or use --force", file.display()).into());
        }
        return Err(e.error.into());
    }
    Ok(summary)
}

fn snapshot(store: &Store, project: Option<&str>, mut out: impl Write) -> Result<Export> {
    let _snapshot = store.db.unchecked_transaction()?;
    let mut report = Export::default();
    Line::OpenPatina { version: VERSION }.write(&mut out)?;
    let sql = format!("SELECT {COLS} FROM records WHERE deleted = 0 AND (?1 IS NULL OR project = ?1) ORDER BY id");
    let mut st = store.db.prepare(&sql)?;
    for row in st.query_map([project], read)? {
        let mut record = row?.record;
        record.links = store.links(&record.id)?;
        let uses = store.history(&record.id)?;
        report.records += 1;
        report.uses += uses.len();
        Line::Record { record: Box::new(record), uses }.write(&mut out)?;
    }
    if let Some(name) = project {
        if report.records == 0 {
            return Err(format!("unknown project {name:?}, check the name or omit --project").into());
        }
        let sql = "SELECT src, rel, dst FROM links JOIN records r ON r.id = src
                   WHERE r.deleted = 0 AND r.project = ?1 AND NOT EXISTS
                   (SELECT 1 FROM records WHERE id = dst AND deleted = 0 AND project = ?1)
                   ORDER BY src, rel, dst";
        let mut st = store.db.prepare(sql)?;
        let rows = st.query_map([name], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        report.outside = rows.collect::<rusqlite::Result<_>>()?;
    } else {
        // rm keeps uses. They no longer have a project or a record to carry them.
        let sql = "SELECT DISTINCT id FROM uses u WHERE NOT EXISTS
                   (SELECT 1 FROM records WHERE id = u.id AND deleted = 0) ORDER BY id";
        let mut st = store.db.prepare(sql)?;
        for id in st.query_map([], |r| r.get::<_, String>(0))? {
            let id = id?;
            let uses = store.history(&id)?;
            report.uses += uses.len();
            Line::History { id, uses }.write(&mut out)?;
        }
    }
    Line::End { records: report.records, uses: report.uses }.write(&mut out)?;
    out.flush()?;
    Ok(report)
}
