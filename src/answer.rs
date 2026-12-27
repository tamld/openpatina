//! Turns hits into an answer. Decisions and knowledge never share a group: a
//! decision was right only under its conditions, and the reader must check them.

use std::fmt::Write;

use crate::engine::Answer;
use crate::record::{DECISION, Record};
use crate::trace::Step;

const PREVIEW: usize = 280;

pub fn text(a: &Answer) -> String {
    let (decisions, rest): (Vec<_>, Vec<_>) = a.hits.iter().map(|(_, r)| r).partition(|r| r.kind == DECISION);
    let mut out = String::new();
    if a.behind > 0 {
        let _ = writeln!(out, "INCOMPLETE - {} new records are still being indexed; ask again soon.\n", a.behind);
    }
    if !decisions.is_empty() {
        out.push_str("DECISIONS - right only under their conditions. Check each condition before you follow one.\n");
        for r in decisions {
            let _ = writeln!(out, "\n[{}] {}{}\n{}", r.id, r.title, notes(r), indent(&r.body));
        }
        out.push('\n');
    }
    if !rest.is_empty() {
        out.push_str("KNOWLEDGE - read the record before you rely on it.\n");
        for r in rest {
            let _ = writeln!(out, "\n[{}] {}{}\n  {}", r.id, r.title, notes(r), preview(&r.body));
        }
    }
    if a.hits.is_empty() {
        out.push_str("Nothing found.\n");
    }
    out
}

pub fn json(a: &Answer) -> serde_json::Value {
    let hits: Vec<_> = a.hits.iter().map(|(score, r)| serde_json::json!({"score": score, "record": r})).collect();
    serde_json::json!({"behind": a.behind, "hits": hits})
}

pub fn trace(steps: &[Step]) -> String {
    if steps.is_empty() {
        return "No links.\n".into();
    }
    steps.iter().map(|s| format!("{}{} -{}-> {}\n", "  ".repeat(s.depth as usize - 1), s.from, s.rel, s.to)).collect()
}

fn notes(r: &Record) -> String {
    if r.status == "superseded" {
        return " (SUPERSEDED - do not follow; `trace --back` shows the newer decision)".into();
    }
    let parts: Vec<&str> = [r.status.as_str(), &r.created].into_iter().filter(|s| !s.is_empty()).collect();
    if parts.is_empty() { String::new() } else { format!(" ({})", parts.join(", ")) }
}

fn indent(body: &str) -> String {
    body.lines().map(|l| format!("  {l}")).collect::<Vec<_>>().join("\n")
}

fn preview(body: &str) -> String {
    let flat = body.split_whitespace().collect::<Vec<_>>().join(" ");
    match flat.char_indices().nth(PREVIEW) {
        Some((at, _)) => format!("{}...", &flat[..at]),
        None => flat,
    }
}
