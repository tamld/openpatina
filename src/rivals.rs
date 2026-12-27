//! Finds active decisions about the same thing, so that two of them do not guide at once unseen.
//!
//! This compares words, not meaning. It can miss a rival, and it can ask once too often;
//! the writer answers with one field. It never judges whether two decisions contradict.

use std::collections::HashSet;

use serde_norway::Mapping;

use crate::Result;
use crate::decision::Decision;
use crate::engine::Engine;
use crate::fault::fault;
use crate::record::Record;
use crate::words::terms;

/// Verbs and quantities. They say what is done and how much, not what it is about.
const COMMON: &str = "use run keep add install build make set turn put start stop choose store write without on off \
    one two three second minute hour day week month year mb gb percent";

pub fn check(e: &Engine, d: &Decision) -> Result<()> {
    let rivals: Vec<_> = e
        .store
        .decisions(&d.project)?
        .into_iter()
        .filter(|r| r.status == "active" && r.id != d.supersedes && !d.coexists_with.contains(&r.id))
        .filter(|r| r.host.is_empty() || d.host.is_empty() || r.host == d.host)
        .filter(|r| same_subject(d, r))
        .take(3)
        .collect();
    let Some(first) = rivals.first() else { return Ok(()) };
    let list: String = rivals.iter().map(|r| format!("  [{}] {}\n", r.id, r.title)).collect();
    let id = &first.id;
    Err(fault(
        "similar_exists",
        format!(
            "nothing stored: an active decision may be about the same thing\n{list}\
             Read it, then send yours again with one of these:\n  \
             \"supersedes\": \"{id}\", \"supersedes_reason\": \"expired\"    it was right, its conditions ended\n  \
             \"supersedes\": \"{id}\", \"supersedes_reason\": \"was_wrong\"  it was never right\n  \
             \"coexists_with\": [\"{id}\"]    both hold, each under its own conditions"
        ),
    ))
}

fn same_subject(d: &Decision, old: &Record) -> bool {
    let (a, b) = (subject(&d.title, &d.project), subject(&old.title, &d.project));
    let smaller = a.len().min(b.len());
    if smaller == 0 {
        return false;
    }
    let shared = a.intersection(&b).count() as f32 / smaller as f32;
    // One takes what the other turned down: a strong sign that they answer the same question.
    let crossed = || {
        let old_rejected = rejected(old).iter().any(|o| within(o, &a));
        old_rejected || d.rejected.iter().any(|r| within(&r.option, &b))
    };
    shared >= 0.6 || (shared >= 0.3 && crossed())
}

/// The words of a title that say what it is about.
pub fn subject(title: &str, project: &str) -> HashSet<String> {
    let common: HashSet<String> = terms(COMMON).into_iter().chain(terms(project)).collect();
    terms(title).into_iter().filter(|t| !common.contains(t) && !t.bytes().all(|b| b.is_ascii_digit())).collect()
}

fn within(option: &str, title: &HashSet<String>) -> bool {
    terms(option).iter().any(|t| title.contains(t))
}

fn rejected(r: &Record) -> Vec<String> {
    let head: Mapping = serde_norway::from_str(&r.body).unwrap_or_default();
    let list = head.get("rejected").and_then(|v| v.as_sequence()).cloned().unwrap_or_default();
    list.iter().filter_map(|v| Some(v.get("option")?.as_str()?.to_owned())).collect()
}
