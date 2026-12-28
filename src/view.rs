//! What an answer contains. The text, the JSON and the MCP answer all come from here,
//! so they say the same and have the same limits.

use serde::Serialize;
use serde_norway::Mapping;

use crate::engine::{Answer, Engine};
use crate::record::{DECISION, Record, Scope};
use crate::{Result, clock};

/// About 1,000 tokens. What does not fit is shortened, and says so.
const BUDGET: usize = 3400;
const PREVIEW: usize = 280;
const LINES: usize = 16;
const CAUSES: usize = 3;

#[derive(Default, Serialize)]
pub struct View {
    /// `found`, `none`, `unknown_scope`, or `incomplete` when a bulk load is still being indexed.
    pub status: &'static str,
    pub decisions: Vec<Item>,
    pub knowledge: Vec<Item>,
    /// What to do next, most useful first.
    pub next: Vec<String>,
}

#[derive(Serialize)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub status: String,
    pub project: String,
    pub created: String,
    pub score: f32,
    /// Reasons not to follow the record as it stands.
    pub warnings: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub history: String,
    pub text: String,
    /// True when `text` is not the whole record.
    pub shortened: bool,
}

pub fn view(e: &Engine, a: Answer, scope: &Scope) -> Result<View> {
    let mut v = View { status: if a.hits.is_empty() { "none" } else { "found" }, ..View::default() };
    let mut left = BUDGET;
    for (score, r) in a.hits {
        let item = item(e, r, score, left)?;
        left = left.saturating_sub(item.1.text.len());
        if item.0 { v.decisions.push(item.1) } else { v.knowledge.push(item.1) }
    }
    if a.behind > 0 {
        v.status = "incomplete";
        v.next.push(format!("{} new records are still being indexed; ask again soon", a.behind));
    }
    if v.status == "none" {
        nothing(e, scope, &mut v)?;
    }
    Ok(v)
}

/// "Nothing" has different causes, and an agent that takes a wrong name for "never decided" goes astray.
fn nothing(e: &Engine, s: &Scope, v: &mut View) -> Result<()> {
    let fields =
        [("project", &s.project), ("host", &s.host), ("task", &s.task), ("kind", &s.kind), ("status", &s.status)];
    for (name, value) in fields.into_iter().filter(|f| !f.1.is_empty()) {
        let known = e.store.values(name)?;
        if !known.contains(value) {
            v.status = "unknown_scope";
            let list = if known.is_empty() { "none".into() } else { known[..known.len().min(20)].join(", ") };
            v.next.push(format!(
                "{name} \"{value}\" does not exist, so this is no sign that nothing was decided. Known: {list}"
            ));
        }
    }
    if v.status == "none" {
        v.next.push("search matches words, not meaning: ask again with other words for the same thing".into());
        if fields.iter().any(|f| !f.1.is_empty()) {
            v.next.push("ask again without project, host, task, kind and status".into());
        }
    }
    Ok(())
}

fn item(e: &Engine, r: Record, score: f32, left: usize) -> Result<(bool, Item)> {
    let decision = r.kind == DECISION;
    let (text, shortened) =
        if decision { decision_text(&r.body, left) } else { clip(&r.body, PREVIEW.min(left.max(80))) };
    let history = e.store.history(&r.id)?;
    let mut warnings = Vec::new();
    if decision {
        let head: Mapping = serde_norway::from_str(&r.body).unwrap_or_default();
        let get = |k: &str| head.get(k).and_then(|v| v.as_str()).unwrap_or_default();
        if r.status == "superseded" {
            let by = e.store.replaced_by(&r.id)?.map(|id| format!(" by {id}")).unwrap_or_default();
            warnings.push(match get("superseded_reason") {
                "expired" => format!("REPLACED{by}: its conditions ended. It may be right again if they return"),
                "was_wrong" => format!("REPLACED{by}: it was never right. Do not reuse its reason"),
                _ => format!("REPLACED{by}: do not follow it"),
            });
        } else if !get("review_by").is_empty() && get("review_by") < clock::today().as_str() {
            warnings.push(format!(
                "OVERDUE since {}: measure its conditions now, before you answer",
                plain(get("review_by"))
            ));
        }
        if r.status != "superseded" {
            causes(e, &r.id, &mut warnings)?;
        }
        if let Some(bad) = history.iter().rev().find(|h| h.effect == "failed") {
            warnings.push(format!("FAILED on {} ({}): {}", plain(&bad.day), plain(&bad.actor), plain(&bad.note)));
        }
    }
    let count = |effect: &str| history.iter().filter(|h| h.effect == effect).count();
    let counts = crate::uses::EFFECTS.iter().map(|effect| (*effect, count(effect))).filter(|c| c.1 > 0);
    let history = counts.map(|(effect, n)| format!("{effect} {n}")).collect::<Vec<_>>().join(", ");
    let Record { id, title, status, project, created, .. } = r;
    let text = text.replace(|c: char| c.is_control() && c != '\n', " ");
    let (id, title, status) = (plain(&id), plain(&title), plain(&status));
    let (project, created) = (plain(&project), plain(&created));
    Ok((decision, Item { id, title, status, project, created, score, warnings, history, text, shortened }))
}

/// What was replaced under a decision that is itself still active. Whether it still holds, the reader must find out.
fn causes(e: &Engine, id: &str, warnings: &mut Vec<String>) -> Result<()> {
    let lost = e.store.lost_causes(id)?;
    for cause in lost.iter().take(CAUSES) {
        let by = e.store.replaced_by(cause)?.map(|id| format!(" by {}", plain(&id))).unwrap_or_default();
        let body = e.store.by_id(cause)?.map(|r| r.body).unwrap_or_default();
        let head: Mapping = serde_norway::from_str(&body).unwrap_or_default();
        let why = match head.get("superseded_reason").and_then(|v| v.as_str()) {
            Some("expired") => ": its conditions ended",
            Some("was_wrong") => ": it was never right",
            _ => "",
        };
        warnings.push(format!(
            "CAUSE REPLACED: this rests on {}, which was replaced{by}{why}. \
             Does the choice still work without it? If what you measured shows that, follow it and say so; if not, or if you cannot tell, check first",
            plain(cause)
        ));
    }
    if lost.len() > CAUSES {
        let more = lost.len() - CAUSES;
        warnings.push(format!("CAUSE REPLACED: {more} more; trace {} shows what this rests on", plain(id)));
    }
    Ok(())
}

/// The whole decision if it fits, otherwise the parts without which it must not be followed.
fn decision_text(body: &str, left: usize) -> (String, bool) {
    let shown = ["id: ", "status: ", "date: ", "superseded_by: ", "superseded_reason: "];
    let full: Vec<&str> = body.lines().filter(|l| !shown.iter().any(|s| l.starts_with(s))).collect();
    let full = full.join("\n");
    if full.len() <= left {
        return (full, false);
    }
    let head: Mapping = serde_norway::from_str(body).unwrap_or_default();
    let mut short = Mapping::new();
    for key in ["choice", "applies_when"] {
        if let Some(value) = head.get(key) {
            short.insert(key.into(), value.clone());
        }
    }
    (clip_lines(&serde_norway::to_string(&short).unwrap_or_default()), true)
}

/// Conditions are never dropped silently: a reader who does not see all of them must know it.
fn clip_lines(text: &str) -> String {
    let all = text.trim_end().lines().count();
    let mut out: Vec<String> = text.lines().take(LINES).map(|l| clip_end(l, PREVIEW).0).collect();
    if all > LINES {
        out.push(format!("... {} more lines: read the whole record before you follow it", all - LINES));
    }
    out.join("\n")
}

/// One line without control characters, so that a record cannot look like a second one.
fn plain(text: &str) -> String {
    clip(&text.replace(|c: char| c.is_control(), " "), PREVIEW).0
}

fn clip(text: &str, most: usize) -> (String, bool) {
    clip_end(&text.split_whitespace().collect::<Vec<_>>().join(" "), most)
}

fn clip_end(text: &str, most: usize) -> (String, bool) {
    match text.char_indices().nth(most) {
        Some((at, _)) => (format!("{}...", &text[..at]), true),
        None => (text.to_owned(), false),
    }
}
