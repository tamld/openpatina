//! Imports a folder of Markdown notes. The files stay the source; the store only mirrors them.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde_norway::{Mapping, Value};

use crate::Result;
use crate::engine::Engine;
use crate::record::{DECISION, KNOWLEDGE, Link, Record, clean_tags};
use crate::uses;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub changed: usize,
    pub unchanged: usize,
    pub removed: usize,
    /// Ids that already belong to a record from another place. The stored record was kept.
    pub kept: Vec<String>,
    /// Files whose header is not valid YAML. They are imported as plain text.
    pub bad_header: Vec<String>,
}

/// Mirror every `.md` file under `root` into the project `project`.
pub fn import(engine: &mut Engine, root: &Path, project: &str) -> Result<Report> {
    // Without the lock, a decision written after the walk would look like a removed file.
    let _lock = engine.exclusive()?;
    let mut files = Vec::new();
    walk(root, &mut files)?;
    files.sort();
    let names: HashMap<String, String> =
        files.iter().filter_map(|f| Some((f.file_stem()?.to_str()?.to_owned(), id(root, f, project)))).collect();
    let ids: HashSet<String> = files.iter().map(|f| id(root, f, project)).collect();
    let mut report = Report::default();
    let (mut changed, mut results, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    for file in &files {
        let id = id(root, file, project);
        let text = String::from_utf8_lossy(&std::fs::read(file)?).into_owned();
        let (record, good) = note(&id, project, file, &text, &names);
        report.bad_header.extend((!good).then(|| id.clone()));
        let old = engine.store.by_id(&id)?;
        // Ids of decisions are the same everywhere, so a strange folder could replace what is stored.
        if let Some(old) = old.as_ref().filter(|old| elsewhere(old, file)) {
            match same(old, &Record { source: old.source.clone(), project: old.project.clone(), ..record }) {
                true => report.unchanged += 1, // a second clone of the same repository
                false => report.kept.push(id),
            }
            continue;
        }
        // Two new files with one id: the first one counts.
        if !seen.insert(id.clone()) {
            report.kept.push(id);
            continue;
        }
        if record.kind == DECISION {
            results.push((id, text));
        }
        if old.is_some_and(|old| same(&old, &record)) {
            report.unchanged += 1;
        } else {
            changed.push(record);
        }
    }
    report.changed = changed.len();
    engine.put(&changed)?;
    for (id, text) in &results {
        uses::restore(&engine.store, id, text)?;
    }
    for (id, source) in engine.store.sources(&format!("{}{}", root.display(), std::path::MAIN_SEPARATOR))? {
        // A fact may name a file as its source without being that file.
        if !ids.contains(&id) && is_from(&id, root, Path::new(&source)) {
            report.removed += usize::from(engine.store.delete(&id)?);
        }
    }
    Ok(report)
}

/// Does this record belong to something else: another file that still exists, or no file at all?
fn elsewhere(old: &Record, file: &Path) -> bool {
    let source = Path::new(&old.source);
    // The same file can be reached by different paths, for example through a link.
    old.source.is_empty()
        || (source != file && source.is_file() && source.canonicalize().ok() != file.canonicalize().ok())
}

/// Was the record made from this file, under whatever project name?
fn is_from(record: &str, root: &Path, file: &Path) -> bool {
    let made = id(root, file, "");
    record == made || (made.starts_with(':') && record.ends_with(&made))
}

fn same(a: &Record, b: &Record) -> bool {
    let key = |r: &Record| {
        let mut links: Vec<_> = r.links.iter().map(|l| (l.rel.clone(), l.to.clone())).collect();
        links.sort();
        links.dedup();
        links
    };
    key(a) == key(b) && Record { links: Vec::new(), ..a.clone() } == Record { links: Vec::new(), ..b.clone() }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let (path, kind) = (entry.path(), entry.file_type()?);
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') || name == "node_modules" || name == "target" {
            continue;
        }
        if kind.is_dir() {
            walk(&path, out)?;
        } else if kind.is_file() && path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// `project:relative/path.md`, but a decision file keeps its own id, the file name.
fn id(root: &Path, file: &Path, project: &str) -> String {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let mut parts = stem.splitn(3, '-');
    if parts.next() == Some("D") && parts.next().is_some_and(|d| d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit()))
    {
        return stem.into_owned();
    }
    let relative = file.strip_prefix(root).unwrap_or(file);
    let parts: Vec<_> = relative.components().map(|c| c.as_os_str().to_string_lossy()).collect();
    format!("{project}:{}", parts.join("/"))
}

fn note(id: &str, project: &str, file: &Path, text: &str, names: &HashMap<String, String>) -> (Record, bool) {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let (head, body, good) = split(text);
    let get = |k: &str| head.get(k).map(plain).unwrap_or_default();
    let title = Some(get("title")).filter(|t| !t.is_empty()).unwrap_or_else(|| stem.replace(['-', '_'], " "));
    let is_decision = head.contains_key("applies_when");
    // A decision keeps its meaning in the header, a note in its text.
    let body = if is_decision {
        serde_norway::to_string(&head).unwrap_or_default()
    } else {
        format!("{}\n{body}", get("summary"))
    };
    let mut links = Vec::new();
    for part in text.split("[[").skip(1) {
        let name = part.split("]]").next().unwrap_or("").split(['|', '#']).next().unwrap_or("").trim();
        if let Some(to) = names.get(name).filter(|to| *to != id) {
            links.push(Link { rel: "links".into(), to: to.clone() });
        }
    }
    if let Some(to) = names.get(&get("supersedes")) {
        links.push(Link { rel: "supersedes".into(), to: to.clone() });
    }
    if let Some(Value::Sequence(evidence)) = head.get("evidence").filter(|_| is_decision) {
        links.extend(evidence.iter().map(|e| Link { rel: "evidence".into(), to: plain(e) }));
    }
    if let Some(Value::Sequence(others)) = head.get("coexists_with").filter(|_| is_decision) {
        links.extend(others.iter().map(|id| Link { rel: "coexists_with".into(), to: plain(id) }));
    }
    let tags: Vec<String> = match head.get("tags") {
        Some(Value::Sequence(t)) => t.iter().map(plain).collect(),
        Some(v) => plain(v).split([',', ' ']).filter(|t| !t.is_empty()).map(str::to_owned).collect(),
        None => Vec::new(),
    };
    let record = Record {
        id: id.into(),
        kind: if is_decision { DECISION } else { KNOWLEDGE }.into(),
        title,
        body: body.trim().into(),
        status: Some(get("epistemic_status")).filter(|s| !s.is_empty()).unwrap_or_else(|| get("status")),
        project: Some(get("project")).filter(|p| is_decision && !p.is_empty()).unwrap_or_else(|| project.into()),
        host: if is_decision { get("host") } else { String::new() },
        task: if is_decision { get("task") } else { String::new() },
        source: file.display().to_string(),
        created: Some(get("created")).filter(|s| !s.is_empty()).unwrap_or_else(|| get("date")),
        tags: clean_tags(&tags),
        links,
    };
    (record, good)
}

/// Header, text, and whether the header was valid.
fn split(text: &str) -> (Mapping, &str, bool) {
    let Some(rest) = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n")) else {
        return (Mapping::new(), text, true);
    };
    let Some(end) = rest.find("\n---") else { return (Mapping::new(), text, false) };
    match serde_norway::from_str(&rest[..end]) {
        Ok(head) => (head, rest[end + 4..].trim_start_matches(['-', '\r', '\n']), true),
        Err(_) => (Mapping::new(), text, false),
    }
}

fn plain(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => serde_norway::to_string(other).unwrap_or_default().trim().to_owned(),
    }
}
