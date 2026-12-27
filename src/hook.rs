//! For clients that can run a program before each request (Claude Code, codex): puts matching decisions
//! into the request, so that they arrive also when the model does not think of asking.
//!
//! It runs on every request, so it says nothing unless a decision clearly fits, and it never stops one.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;
use serde_json::json;

use crate::engine::Engine;
use crate::record::{DECISION, Scope};
use crate::rivals::subject;
use crate::words::terms;
use crate::{Result, answer, project, view};

const MOST: usize = 2;
const BEFORE: &str = "From OpenPatina (`recall`), the memory of the agents on this machine, because these decisions share words with the \
    request. Ignore them if they are about something else. If you use one, report it with `decision_used` or `recall used`.\n";

/// What the clients send. Everything else in it is ignored.
#[derive(Deserialize)]
struct Event {
    prompt: String,
    cwd: String,
}

/// The reply for the client, or nothing when no decision fits.
pub fn reply(home: &Path, input: &str) -> Result<Option<String>> {
    let event: Event = serde_json::from_str(input)?;
    if !home.exists() {
        return Ok(None); // nothing stored yet, and looking must not create it
    }
    let here = project::find(Path::new(&event.cwd))?.map(|p| p.name).unwrap_or_default();
    let e = Engine::open(home)?;
    let scope = Scope { kind: DECISION.into(), ..Scope::default() };
    let mut found = e.ask_from(&here, &event.prompt, &scope, 10)?;
    let asked: HashSet<String> = terms(&event.prompt).into_iter().collect();
    found.hits.retain(|(_, r)| fits(&asked, &subject(&r.title, &r.project), &subject(&r.tags.join(" "), &r.project)));
    found.hits.truncate(MOST);
    if found.hits.is_empty() {
        return Ok(None);
    }
    let text = format!("{BEFORE}{}", answer::text(&view::view(&e, found, &scope)?));
    let out = json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": text}});
    Ok(Some(out.to_string()))
}

/// One shared word is chance ("port"). Two that make up a good part of the title are a subject, and so are three.
fn fits(asked: &HashSet<String>, title: &HashSet<String>, tags: &HashSet<String>) -> bool {
    let shared = asked.intersection(title).count();
    let with_tags = asked.iter().filter(|a| title.contains(*a) || tags.contains(*a)).count();
    (shared >= 2 && shared * 5 >= title.len() * 2) || with_tags >= 3
}
