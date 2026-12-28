//! Adding single records by hand or by an agent.

use crate::engine::Engine;
use crate::fault::fault;
use crate::record::{DECISION, KNOWLEDGE, Record};
use crate::{Result, clock};

/// Fill in what the caller left out, check the rest, store it.
pub fn add(e: &mut Engine, mut r: Record) -> Result<Record> {
    let named = !r.id.is_empty();
    prepare(&mut r)?;
    let _lock = e.exclusive()?; // nobody may take the id between the look and the write
    free(e, &r, named)?;
    e.put(std::slice::from_ref(&r))?;
    Ok(r)
}

/// A fact never replaces a decision, and another fact only when the caller names it.
pub fn free(e: &Engine, r: &Record, named: bool) -> Result<()> {
    let Some(old) = e.store.by_id(&r.id)? else { return Ok(()) };
    if old.kind == DECISION {
        return Err(fault("exists", format!("{} is a decision; a fact cannot replace it", r.id)));
    }
    if !named && (&old.title, &old.body) != (&r.title, &r.body) {
        return Err(fault(
            "exists",
            format!("{0} exists with another text; read it, then use `id` {0} to replace it", r.id),
        ));
    }
    Ok(())
}

/// What was stored and where, so that a wrong project is seen at once.
pub fn stored(r: &Record) -> String {
    let mut out = format!("stored {}", r.id);
    if !r.project.is_empty() {
        out += &format!("\nproject {}", r.project);
    }
    if r.kind == DECISION && !r.source.is_empty() {
        out += &format!("\nfile {}", crate::shell::path(&r.source));
    }
    out
}

pub fn prepare(r: &mut Record) -> Result<()> {
    if r.title.trim().is_empty() {
        return Err("title: required".into());
    }
    if r.kind.is_empty() {
        r.kind = KNOWLEDGE.into();
    }
    if r.kind == DECISION {
        return Err(
            "a decision needs its conditions and trade-off: use `recall decide` or the decision_record tool".into()
        );
    }
    if r.created.is_empty() {
        r.created = clock::today();
    }
    if r.id.is_empty() {
        let words = r.title.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).take(8);
        let slug = words.map(str::to_lowercase).collect::<Vec<_>>().join("-");
        r.id = format!("{}-{}-{slug}", r.kind, r.created.replace('-', ""));
    }
    Ok(())
}
