//! What happened after a record was recalled. Events are only added, never changed.

use std::io::Write;
use std::path::Path;

use crate::engine::Engine;
use crate::fault::{fault, not_found};
use crate::record::DECISION;
use crate::store::Store;
use crate::{Result, clock};

/// The first three say what a record did to the work, the last two how the choice turned out.
pub const EFFECTS: [&str; 5] = ["followed", "changed_plan", "not_applicable", "worked", "failed"];
const RESULTS: [&str; 2] = ["worked", "failed"];
const HEADING: &str = "## History";

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub day: String,
    pub effect: String,
    pub note: String,
    pub actor: String,
}

impl Store {
    pub fn log_use(&self, id: &str, e: &Event) -> Result<()> {
        self.must_be_writable()?;
        self.db.execute("INSERT INTO uses VALUES (?1,?2,?3,?4,?5)", [&e.day, id, &e.effect, &e.note, &e.actor])?;
        Ok(())
    }

    /// Everything reported about a record, oldest first.
    pub fn history(&self, id: &str) -> Result<Vec<Event>> {
        let mut st =
            self.db.prepare_cached("SELECT day, effect, note, actor FROM uses WHERE id = ?1 ORDER BY rowid")?;
        let event =
            |r: &rusqlite::Row| Ok(Event { day: r.get(0)?, effect: r.get(1)?, note: r.get(2)?, actor: r.get(3)? });
        Ok(st.query_map([id], event)?.collect::<rusqlite::Result<_>>()?)
    }

    /// How often each effect was reported.
    pub fn use_counts(&self) -> Result<Vec<(String, i64)>> {
        let mut st = self.db.prepare_cached("SELECT effect, count(*) FROM uses GROUP BY effect ORDER BY 2 DESC, 1")?;
        Ok(st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?)
    }
}

/// Report what a record did, or how a decision turned out. A result also goes into the file
/// of the decision, because it must survive the loss of this machine. Returns that file.
pub fn used(e: &Engine, id: &str, effect: &str, note: &str, actor: &str) -> Result<Option<String>> {
    if !EFFECTS.contains(&effect) {
        return Err(fault("refused", format!("effect: one of {}", EFFECTS.join(", "))));
    }
    let note = one_line(note);
    if note.is_empty() {
        return Err(fault("refused", "note: say in one sentence what you did or what happened"));
    }
    let _lock = e.exclusive()?;
    let r = e.store.by_id(id)?.ok_or_else(|| not_found(id))?;
    let actor = actor.replace(['(', ')', '\n', '\r'], " ").trim().to_owned();
    let event = Event { day: clock::today(), effect: effect.into(), note, actor };
    e.store.log_use(id, &event)?;
    if r.kind != DECISION || !RESULTS.contains(&effect) || e.store.detached(id)? || !Path::new(&r.source).is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&r.source)?;
    let line = format!("- {} {} ({}): {}\n", event.day, event.effect, event.actor, event.note);
    let head = if text.lines().any(|l| l == HEADING) { String::new() } else { format!("\n{HEADING}\n\n") };
    let gap = if text.ends_with('\n') { "" } else { "\n" };
    let mut file = std::fs::OpenOptions::new().append(true).open(&r.source)?;
    file.write_all(format!("{gap}{head}{line}").as_bytes())?;
    Ok(Some(r.source))
}

/// Take over results from the file of a decision that this store does not know yet.
pub fn restore(store: &Store, id: &str, text: &str) -> Result<()> {
    let mut known = store.history(id)?;
    for event in text.lines().skip_while(|l| *l != HEADING).filter_map(parse) {
        // The same thing can happen twice on one day, so each known event answers for one line only.
        match known.iter().position(|k| *k == event) {
            Some(at) => drop(known.swap_remove(at)),
            None => store.log_use(id, &event)?,
        }
    }
    Ok(())
}

fn parse(line: &str) -> Option<Event> {
    let (day, rest) = line.strip_prefix("- ")?.split_once(' ')?;
    let (effect, rest) = rest.split_once(" (")?;
    let (actor, note) = rest.split_once("): ")?;
    let good = clock::is_date(day) && RESULTS.contains(&effect) && !note.trim().is_empty();
    good.then(|| Event { day: day.into(), effect: effect.into(), note: note.trim().into(), actor: actor.into() })
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
