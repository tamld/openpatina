//! What an agent should know about a project before it starts. Short on purpose.

use std::fmt::Write;
use std::path::Path;

use serde_norway::Mapping;

use crate::engine::Engine;
use crate::project::Project;
use crate::{Result, clock};

const SHOWN: usize = 3;

/// Never creates a data folder: asking for instructions must not change anything.
pub fn at(dir: &Path, here: Option<&Project>) -> Result<String> {
    let Some(project) = here else { return Ok(String::new()) };
    if !dir.join("records.sqlite").exists() {
        return Ok(start(&project.name));
    }
    brief(&Engine::open(dir)?, &project.name)
}

pub fn brief(e: &Engine, project: &str) -> Result<String> {
    let all = e.store.decisions(project)?;
    if all.is_empty() {
        return Ok(start(project));
    }
    let today = clock::today();
    let (mut active, mut overdue, mut failed) = (0, Vec::new(), Vec::new());
    for r in all.iter().filter(|r| r.status == "active") {
        active += 1;
        let head: Mapping = serde_norway::from_str(&r.body).unwrap_or_default();
        if head.get("review_by").and_then(|v| v.as_str()).is_some_and(|d| d < today.as_str()) {
            overdue.push(r.id.as_str());
        }
        if e.store.history(&r.id)?.iter().any(|h| h.effect == "failed") {
            failed.push(r.id.as_str());
        }
    }
    let mut out = format!("THIS PROJECT\n  {project}: {active} active decisions, {} replaced\n", all.len() - active);
    for (label, ids) in [("overdue for review", &overdue), ("failed before", &failed)] {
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
