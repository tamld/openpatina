//! Adding single records by hand or by an agent.

use crate::engine::Engine;
use crate::record::{DECISION, KNOWLEDGE, Record};
use crate::{Result, clock};

/// Fill in what the caller left out, check the rest, store it.
pub fn add(e: &mut Engine, mut r: Record) -> Result<Record> {
    prepare(&mut r)?;
    e.put(std::slice::from_ref(&r))?;
    Ok(r)
}

/// What was stored and where, so that a wrong project is seen at once.
pub fn stored(r: &Record) -> String {
    let mut out = format!("stored {}", r.id);
    if !r.project.is_empty() {
        out += &format!("\nproject {}", r.project);
    }
    if r.kind == DECISION && !r.source.is_empty() {
        out += &format!("\nfile {}", r.source);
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
