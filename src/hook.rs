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
    let prompt = std::env::home_dir().map_or_else(|| event.prompt.clone(), |h| without_home(&event.prompt, &h));
    let mut found = e.ask_from(&here, &prompt, &scope, 10)?;
    let asked: HashSet<String> = terms(&prompt).into_iter().collect();
    found.hits.retain(|(_, r)| fits(&asked, &subject(&r.title, &r.project), &subject(&r.tags.join(" "), &r.project)));
    found.hits.truncate(MOST);
    if found.hits.is_empty() {
        return Ok(None);
    }
    let text = format!("{BEFORE}{}", answer::text(&view::view(&e, found, &scope)?));
    let out = json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": text}});
    Ok(Some(out.to_string()))
}

/// The name of the user's folder is in most paths, but no request is about it. Left in, a decision that names
/// the user would fit every request with a path in it.
fn without_home(text: &str, home: &Path) -> String {
    let part = |p: Option<&std::ffi::OsStr>| p.map(|n| n.to_string_lossy().to_lowercase()).filter(|n| !n.is_empty());
    let (Some(user), Some(above)) = (part(home.file_name()), part(home.parent().and_then(Path::file_name))) else {
        return text.to_owned();
    };
    // Claude Code writes whole paths as one name: C--Users-anna-lee-project.
    let joined = format!("-{above}-{}", user.replace(|c: char| !c.is_alphanumeric(), "-"));
    let clean = |word: &str| {
        let mut kept: Vec<String> = Vec::new();
        for piece in word.split(['/', '\\']).filter(|p| !p.is_empty()) {
            let low = piece.to_lowercase();
            let whole = |rest: &str| !rest.starts_with(char::is_alphanumeric);
            let after_above = kept.last().is_some_and(|k| *k == above);
            kept.push(match (low.strip_prefix(&user), low.split_once(&joined)) {
                (Some(rest), _) if after_above && whole(rest) => rest.to_owned(),
                (_, Some((_, rest))) if whole(rest) => rest.to_owned(),
                _ => low,
            });
        }
        kept.join("/")
    };
    let words = text.split_whitespace().map(|w| if w.contains(['/', '\\']) { clean(w) } else { w.to_owned() });
    words.collect::<Vec<_>>().join(" ")
}

/// One shared word is chance ("port"). Two that make up a good part of the title are a subject, and so are three.
fn fits(asked: &HashSet<String>, title: &HashSet<String>, tags: &HashSet<String>) -> bool {
    let shared = asked.intersection(title).count();
    let with_tags = asked.iter().filter(|a| title.contains(*a) || tags.contains(*a)).count();
    (shared >= 2 && shared * 5 >= title.len() * 2) || with_tags >= 3
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::without_home;

    #[test]
    fn the_folder_of_the_user_is_no_subject_but_the_rest_of_a_path_is() {
        let home = Path::new("/people/anna.lee");
        for (given, left) in [
            (r"open C:\people\anna.lee\shop\queue.yml", "open c:/people//shop/queue.yml"),
            (r#"{"path":"C:\\people\\Anna.Lee\\shop"}"#, r#"{"path":"c:/people//shop"}"#),
            ("ls /c/people/anna.lee", "ls c/people/"),
            ("cat /x/C--people-anna-lee-shop/notes.md", "cat x/-shop/notes.md"),
            (r"C:\people\anna.lee>ssh box", "c:/people/>ssh box"),
        ] {
            assert_eq!(without_home(given, home), left);
        }
        for same in ["ask anna.lee about the queue", "people/anna.leeds/x", "notes/anna.lee/x"] {
            assert_eq!(without_home(same, home), same);
        }
        assert_eq!(without_home("cd /root/x", Path::new("/root")), "cd /root/x");
    }
}
