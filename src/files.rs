//! Reports about moving a memory. The export file itself is independent of --json.

use std::path::Path;

use openpatina::{Result, engine::Engine, import, transfer};
use serde_json::json;

pub fn markdown(e: &mut Engine, folder: &Path, project: Option<String>, json: bool) -> Result<()> {
    let folder = folder.canonicalize().map_err(|e| format!("{}: {e}", folder.display()))?;
    let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let r = import::import(e, &folder, &project.unwrap_or(name))?;
    for f in &r.bad_header {
        eprintln!("header is not valid YAML, imported as plain text: {f}");
    }
    for id in &r.kept {
        eprintln!("not imported, this id is already stored from another place: {id}");
    }
    if json {
        let report = json!({"changed": r.changed, "unchanged": r.unchanged, "removed": r.removed,
            "bad_header": r.bad_header, "not_imported": r.kept});
        println!("{report}");
    } else {
        println!("changed {}  unchanged {}  removed {}", r.changed, r.unchanged, r.removed);
    }
    Ok(())
}

pub fn export(home: &Path, file: &Path, project: Option<&str>, force: bool, json: bool) -> Result<()> {
    eprintln!("warning: secrets are not filtered");
    let report = transfer::export(home, file, project, force)?;
    if json {
        println!("{}", serde_json::to_string(&report)?);
    } else {
        println!("exported {} records and {} uses", report.records, report.uses);
        for (from, rel, to) in report.outside {
            println!("link outside export: {from:?} {rel:?} {to:?}");
        }
    }
    Ok(())
}

pub fn restore(home: &Path, file: &Path, json: bool) -> Result<()> {
    let r = transfer::restore(home, file)?;
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else {
        println!("added {}  skipped {}  added uses {}", r.added, r.skipped, r.uses);
    }
    Ok(())
}
