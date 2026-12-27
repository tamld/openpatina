//! Adding single records by hand or by an agent.

use crate::engine::Engine;
use crate::record::{DECISION, KNOWLEDGE, Record};
use crate::{Result, clock};

/// Fill in what the caller left out, check the rest, store it. Returns the id.
pub fn add(e: &mut Engine, mut r: Record) -> Result<String> {
    prepare(&mut r)?;
    let id = r.id.clone();
    e.put(&[r])?;
    Ok(id)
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
