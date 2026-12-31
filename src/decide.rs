//! Stores a decision, and retires the one it replaces.

use std::io::Write;
use std::path::Path;

use serde::Serialize;

use crate::decision::Decision;
use crate::engine::Engine;
use crate::fault::{fault, not_found};
use crate::project::Project;
use crate::record::{DECISION, Link, Record};
use crate::{Result, clock, rivals};

#[derive(Serialize)]
struct Header<'a> {
    id: &'a str,
    status: &'a str,
    date: &'a str,
    #[serde(flatten)]
    decision: &'a Decision,
}

/// Fill in the project and its decision folder from the place where the caller works, then store.
pub fn record_here(e: &mut Engine, mut d: Decision, folder: Option<&Path>, here: Option<&Project>) -> Result<Record> {
    if d.project.is_empty() {
        d.project = here.map(|p| p.name.clone()).unwrap_or_default();
    }
    // A decision about another project does not belong into this repository.
    let default = here.filter(|p| p.name == d.project).and_then(|p| p.decisions.as_deref());
    record(e, &d, folder.or(default))
}

/// Check and store a decision. With `folder`, also write it as a Markdown file there.
pub fn record(e: &mut Engine, d: &Decision, folder: Option<&Path>) -> Result<Record> {
    let problems = d.problems();
    if !problems.is_empty() {
        return Err(fault("refused", format!("decision refused:\n  - {}", problems.join("\n  - "))));
    }
    // From here on nobody else may store a decision: the checks below must still hold when we write.
    let _lock = e.exclusive()?;
    let today = clock::today();
    let words = d.title.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).take(8);
    let slug = words.map(str::to_ascii_lowercase).collect::<Vec<_>>().join("-");
    if slug.is_empty() {
        return Err(fault("refused", "title: needs letters a-z or digits"));
    }
    let id = format!("D-{}-{slug}", today.replace('-', ""));
    if e.store.by_id(&id)?.is_some() {
        return Err(fault("exists", format!("{id} exists; use another title, or `supersedes` to replace it")));
    }
    let decision = |id: &String| e.store.by_id(id)?.filter(|r| r.kind == DECISION).ok_or_else(|| not_found(id));
    let old = if d.supersedes.is_empty() { None } else { Some(decision(&d.supersedes)?) };
    let causes = d.because_of.iter().map(decision).collect::<Result<Vec<_>>>()?;
    if let Some(old) = old.iter().chain(&causes).find(|o| o.status == "superseded") {
        let by = e.store.replaced_by(&old.id)?.unwrap_or_default();
        return Err(fault("exists", format!("{} was already replaced by {by}; read that one first", old.id)));
    }
    for id in &d.coexists_with {
        decision(id)?;
    }
    rivals::check(e, d)?;

    let body = serde_norway::to_string(&Header { id: &id, status: "active", date: &today, decision: d })?;
    let mut source = String::new();
    if let Some(folder) = folder {
        std::fs::create_dir_all(folder)?;
        let path = folder.canonicalize()?.join(format!("{id}.md"));
        let mut file = std::fs::File::create_new(&path)?;
        write!(file, "---\n{body}---\n\n# {}\n", d.title)?;
        source = path.display().to_string();
    }
    let link = |rel: &str, to: &String| Link { rel: rel.into(), to: to.clone() };
    let mut links: Vec<Link> = d.evidence.iter().map(|e| link("evidence", e)).collect();
    links.extend(d.coexists_with.iter().map(|id| link("coexists_with", id)));
    links.extend(d.because_of.iter().map(|id| link("because_of", id)));
    if old.is_some() {
        links.push(link("supersedes", &d.supersedes));
    }
    let new = Record {
        id: id.clone(),
        kind: DECISION.into(),
        title: d.title.clone(),
        body: body.trim().into(),
        status: "active".into(),
        project: d.project.clone(),
        host: d.host.clone(),
        task: d.task.clone(),
        source,
        created: today,
        tags: d.tags.clone(),
        links,
    };
    let mut changes = vec![new.clone()];
    if let Some(mut old) = old {
        let state = format!("status: superseded\nsuperseded_by: {id}\nsuperseded_reason: {}\n", d.supersedes_reason);
        if !e.store.detached(&old.id)? && Path::new(&old.source).is_file() {
            replace_file(Path::new(&old.source), &retire(&std::fs::read_to_string(&old.source)?, &state))?;
        }
        old.body = retire(&old.body, &state);
        old.status = "superseded".into();
        changes.push(old);
    }
    e.put(&changes)?;
    Ok(new)
}

/// Puts `state` where the header says `status`, however that is written, or at the end of the header.
fn retire(text: &str, state: &str) -> String {
    let fenced = text.starts_with("---");
    let (mut out, mut done) = (String::new(), false);
    for (n, line) in text.split_inclusive('\n').enumerate() {
        let end = fenced && n > 0 && line.starts_with("---");
        if !done && (end || is_status(line)) {
            out.push_str(state);
            done = true;
            if !end {
                continue;
            }
        }
        out.push_str(line);
    }
    if !done {
        out = format!("{}\n{state}", out.trim_end());
    }
    out
}

/// YAML allows quotes around a key and spaces after it.
fn is_status(line: &str) -> bool {
    line.split_once(':').is_some_and(|(key, _)| key.trim_end().trim_matches(['"', '\'']) == "status")
}

/// A reader sees the old file or the new one, never half of it.
fn replace_file(path: &Path, text: &str) -> Result<()> {
    let new = path.with_extension("md.new");
    let _ = std::fs::remove_file(&new); // left by a crash
    std::fs::File::create_new(&new)?.write_all(text.as_bytes())?;
    Ok(std::fs::rename(new, path)?)
}
