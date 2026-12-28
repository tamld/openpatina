//! What an agent should know about a project before it starts. Short on purpose.

use std::fmt::Write;
use std::path::Path;

use serde_norway::Mapping;

use crate::engine::Engine;
use crate::project::Project;
use crate::shell;
use crate::{Result, clock};

const SHOWN: usize = 3;

/// Never creates a data folder: asking for instructions must not change anything.
pub fn at(dir: &Path, here: Option<&Project>) -> Result<String> {
    let Some(project) = here else { return Ok(String::new()) };
    let e = if dir.join("records.sqlite").exists() { Some(Engine::open(dir)?) } else { None };
    let waiting = waiting(e.as_ref(), project)?;
    let brief = match &e {
        Some(e) => brief(e, &project.name)?,
        None => String::new(),
    };
    Ok(match (brief.is_empty(), waiting.is_empty()) {
        (true, true) => start(&project.name),
        (true, false) => format!("THIS PROJECT\n  {}: no decisions in the memory yet.\n{waiting}", project.name),
        _ => brief + &waiting,
    })
}

/// Decision files that came with the repository, for example with a clone, and were never imported.
/// Not done by itself: the files of a strange repository should be read first.
fn waiting(e: Option<&Engine>, project: &Project) -> Result<String> {
    let Some(folder) = &project.decisions else { return Ok(String::new()) };
    let path = folder.strip_prefix(&project.root).unwrap_or(folder).display().to_string();
    let files = match std::fs::read_dir(folder) {
        Ok(files) => files,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Ok(format!("  {path}: cannot be read ({e}), there may be decisions in it\n")),
    };
    let mut new = 0;
    for file in files.flatten().filter(|f| f.file_type().is_ok_and(|t| t.is_file())) {
        let name = file.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".md").filter(|id| id.starts_with("D-")) else { continue };
        new += usize::from(match e {
            Some(e) => e.store.by_id(id)?.is_none(),
            None => true,
        });
    }
    if new == 0 {
        return Ok(String::new());
    }
    let word = |text: &str, name: &str| shell::word(text).unwrap_or_else(|| name.into());
    Ok(format!(
        "  {new} decision file{} in {path} not in the memory. If you trust this repository, run in its top folder:\n    \
         recall import {} --project {}\n",
        if new == 1 { " is" } else { "s are" },
        word(&path, "<folder>"),
        word(&project.name, "<name>")
    ))
}

fn brief(e: &Engine, project: &str) -> Result<String> {
    let all = e.store.decisions(project)?;
    if all.is_empty() {
        return Ok(String::new());
    }
    let today = clock::today();
    let (mut active, mut overdue, mut failed, mut shaken) = (0, Vec::new(), Vec::new(), Vec::new());
    for r in all.iter().filter(|r| r.status == "active") {
        active += 1;
        let head: Mapping = serde_norway::from_str(&r.body).unwrap_or_default();
        if head.get("review_by").and_then(|v| v.as_str()).is_some_and(|d| d < today.as_str()) {
            overdue.push(r.id.as_str());
        }
        if e.store.history(&r.id)?.iter().any(|h| h.effect == "failed") {
            failed.push(r.id.as_str());
        }
        if !e.store.lost_causes(&r.id)?.is_empty() {
            shaken.push(r.id.as_str());
        }
    }
    let mut out = format!("THIS PROJECT\n  {project}: {active} active decisions, {} replaced\n", all.len() - active);
    for (label, ids) in [("overdue for review", &overdue), ("failed before", &failed), ("cause was replaced", &shaken)]
    {
        if !ids.is_empty() {
            let _ = writeln!(out, "  {label}: {}", ids.len());
            ids.iter().take(SHOWN).for_each(|id| out.push_str(&format!("    {id}\n")));
        }
    }
    Ok(out)
}

fn start(project: &str) -> String {
    format!(
        "THIS PROJECT\n  {project}: no decisions yet. To start, read its ADRs, instruction files and Git history,\n  \
         and show the user up to five decisions as drafts. Do not invent a condition or a trade-off that\n  \
         the sources do not state: ask the user. Store only what the user confirms.\n"
    )
}
