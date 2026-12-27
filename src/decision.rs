//! Decision records. A decision is refused without its conditions, because a
//! choice that is remembered without its context gets repeated in the wrong place.

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::engine::Engine;
use crate::record::{DECISION, Link, Record};
use crate::{Result, clock};

pub const EFFECTS: [&str; 3] = ["followed", "changed_plan", "not_applicable"];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Decision {
    pub title: String,
    pub choice: String,
    pub reason: String,
    pub trade_off: String,
    pub applies_when: Vec<String>,
    pub rejected: Vec<Rejected>,
    pub evidence: Vec<String>,
    pub decided_by: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub project: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub host: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub task: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub review_by: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub supersedes: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rejected {
    pub option: String,
    pub why_not: String,
}

#[derive(Serialize)]
struct Header<'a> {
    id: &'a str,
    status: &'a str,
    date: &'a str,
    #[serde(flatten)]
    decision: &'a Decision,
}

impl Decision {
    /// Everything that is wrong, so the caller can fix it in one go.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, value) in
            [("title", &self.title), ("choice", &self.choice), ("reason", &self.reason), ("trade_off", &self.trade_off)]
        {
            if value.trim().is_empty() {
                out.push(format!("{name}: required text"));
            }
        }
        for (name, list) in [("applies_when", &self.applies_when), ("evidence", &self.evidence)] {
            if list.is_empty() || list.iter().any(|v| v.trim().is_empty()) {
                out.push(format!("{name}: required list of texts"));
            }
        }
        if self.rejected.is_empty()
            || self.rejected.iter().any(|r| r.option.trim().is_empty() || r.why_not.trim().is_empty())
        {
            out.push(
                "rejected: at least one {option, why_not}; with no alternative it is a fact, use `recall add`".into(),
            );
        }
        match self.decided_by.as_str() {
            "agent" => {}
            "owner" if self.evidence.iter().any(|e| e.starts_with("owner:")) => {}
            "owner" => {
                out.push("evidence: an owner decision needs an entry 'owner: <date>, <what the owner said>'".into())
            }
            _ => out.push("decided_by: owner or agent".into()),
        }
        if !self.review_by.is_empty() && !clock::is_date(&self.review_by) {
            out.push("review_by: a date, YYYY-MM-DD".into());
        }
        out
    }
}

/// Check and store a decision. With `folder`, also write it as a Markdown file there.
pub fn record(e: &mut Engine, d: &Decision, folder: Option<&Path>) -> Result<String> {
    let problems = d.problems();
    if !problems.is_empty() {
        return Err(format!("decision refused:\n  - {}", problems.join("\n  - ")).into());
    }
    let today = clock::today();
    let slug: Vec<String> = d
        .title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(8)
        .map(str::to_ascii_lowercase)
        .collect();
    let id = format!("D-{}-{}", today.replace('-', ""), slug.join("-"));
    if slug.is_empty() {
        return Err("title: needs letters a-z or digits".into());
    }
    if e.store.by_id(&id)?.is_some() {
        return Err(format!("{id} exists; use another title, or `supersedes` to replace it").into());
    }
    let old = match d.supersedes.as_str() {
        "" => None,
        s => Some(
            e.store.by_id(s)?.filter(|r| r.kind == DECISION).ok_or_else(|| format!("supersedes: no decision {s}"))?,
        ),
    };
    let body = serde_norway::to_string(&Header { id: &id, status: "active", date: &today, decision: d })?;
    let mut source = String::new();
    if let Some(folder) = folder {
        std::fs::create_dir_all(folder)?;
        let path = folder.canonicalize()?.join(format!("{id}.md"));
        let mut file = std::fs::File::create_new(&path)?;
        write!(file, "---\n{body}---\n\n# {}\n", d.title)?;
        source = path.display().to_string();
    }
    let mut links: Vec<Link> = d.evidence.iter().map(|e| Link { rel: "evidence".into(), to: e.clone() }).collect();
    if old.is_some() {
        links.push(Link { rel: "supersedes".into(), to: d.supersedes.clone() });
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
    let mut changes = vec![new];
    if let Some(mut old) = old {
        retire_file(&old.source, &id)?;
        old.body = retired(&old.body, &id);
        old.status = "superseded".into();
        changes.push(old);
    }
    e.put(&changes)?;
    Ok(id)
}

fn retired(text: &str, by: &str) -> String {
    text.replacen("status: active", &format!("status: superseded\nsuperseded_by: {by}"), 1)
}

fn retire_file(path: &str, by: &str) -> Result<()> {
    if !path.is_empty() && Path::new(path).is_file() {
        std::fs::write(path, retired(&std::fs::read_to_string(path)?, by))?;
    }
    Ok(())
}

/// Note what a recalled decision did to the work. This is the proof that the memory is used.
pub fn used(e: &Engine, id: &str, effect: &str, note: &str, actor: &str) -> Result<()> {
    if !EFFECTS.contains(&effect) {
        return Err(format!("effect: one of {}", EFFECTS.join(", ")).into());
    }
    if note.trim().is_empty() {
        return Err("note: say what you did because of the record".into());
    }
    if e.store.by_id(id)?.is_none() {
        return Err(format!("no record: {id}").into());
    }
    e.store.log_use(&clock::today(), id, effect, note.trim(), actor)
}
