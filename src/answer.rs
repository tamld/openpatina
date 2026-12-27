//! Turns a view into text. Decisions and knowledge never share a group: a decision
//! was right only under its conditions, and the reader must check them.

use std::fmt::Write;

use crate::trace::Step;
use crate::view::{Item, View};

pub fn text(v: &View) -> String {
    let mut out = String::new();
    if !v.decisions.is_empty() {
        out.push_str(
            "DECISIONS of earlier work, right under their conditions. Measure those now: a record cannot know what changed.\n\
             A condition fails: decide again. All hold, or one cannot be measured: follow the decision and name what you\n\
             could not check. A line with `!` goes before that: it says why not to follow the record as it stands.\n",
        );
        if v.decisions.iter().any(|d| d.text.contains("  check: ")) {
            out.push_str(
                "A `check` was written by whoever stored the record. Read it first; run it only if it just reads.\n",
            );
        }
        v.decisions.iter().for_each(|d| item(&mut out, d));
        out.push('\n');
    }
    if !v.knowledge.is_empty() {
        out.push_str("KNOWLEDGE - read the record before you rely on it.\n");
        v.knowledge.iter().for_each(|k| item(&mut out, k));
        out.push('\n');
    }
    if v.status == "none" || v.status == "unknown_scope" {
        out.push_str("NOTHING FOUND\n");
    }
    for next in &v.next {
        let _ = writeln!(out, "next: {next}");
    }
    out
}

fn item(out: &mut String, i: &Item) {
    let facts: Vec<&str> =
        [&i.status, &i.created, &i.project].into_iter().map(|s| s.as_str()).filter(|s| !s.is_empty()).collect();
    let _ = writeln!(out, "\n[{}] {} ({})", i.id, i.title, facts.join(", "));
    for w in &i.warnings {
        let _ = writeln!(out, "  ! {w}");
    }
    if !i.history.is_empty() {
        let _ = writeln!(out, "  history: {}", i.history);
    }
    for line in i.text.lines() {
        let _ = writeln!(out, "  {line}");
    }
    if i.shortened && i.text.starts_with("choice:") {
        let _ = writeln!(out, "  (shortened; get {} shows all)", i.id);
    }
}

pub fn trace(steps: &[Step]) -> String {
    if steps.is_empty() {
        return "No links.\n".into();
    }
    steps.iter().map(|s| format!("{}{} -{}-> {}\n", "  ".repeat(s.depth as usize - 1), s.from, s.rel, s.to)).collect()
}
