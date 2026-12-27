//! What makes a decision acceptable, and what happens when it is replaced.

mod common;

use agent_recall::decision::{self, Decision, Rejected};
use agent_recall::engine::Engine;
use agent_recall::import::import;
use common::Temp;

fn good() -> Decision {
    Decision {
        title: "Use SQLite for the queue".into(),
        choice: "SQLite".into(),
        reason: "One machine".into(),
        trade_off: "No second machine".into(),
        applies_when: vec!["One machine".into()],
        rejected: vec![Rejected { option: "Redis".into(), why_not: "One more service".into() }],
        evidence: vec!["file:load-test.md".into()],
        decided_by: "agent".into(),
        ..Decision::default()
    }
}

#[test]
fn a_decision_without_context_is_refused_with_every_reason() {
    let t = Temp::new();
    let mut e = t.engine();
    let bad = Decision {
        applies_when: vec![],
        trade_off: " ".into(),
        rejected: vec![],
        decided_by: "owner".into(),
        ..good()
    };
    let why = decision::record(&mut e, &bad, None).unwrap_err().to_string();
    for part in ["applies_when", "trade_off", "rejected", "owner:"] {
        assert!(why.contains(part), "{part} missing in: {why}");
    }
    assert_eq!(e.store.count().unwrap(), 0);
}

#[test]
fn a_new_decision_retires_the_old_one_in_store_and_file() {
    let t = Temp::new();
    let mut e = t.engine();
    let folder = t.0.join("decisions");
    let old = decision::record(&mut e, &good(), Some(&folder)).unwrap();
    let next = Decision { title: "Use Redis for the queue".into(), supersedes: old.clone(), ..good() };
    let new = decision::record(&mut e, &next, Some(&folder)).unwrap();
    assert_eq!(e.store.by_id(&old).unwrap().unwrap().status, "superseded");
    assert!(
        std::fs::read_to_string(folder.join(format!("{old}.md"))).unwrap().contains(&format!("superseded_by: {new}"))
    );
    assert_eq!(e.store.trace(&old, true, 1).unwrap()[0].from, new);
    // The files alone must give the same memory back.
    let mut other = Engine::open(&t.0.join("other")).unwrap();
    import(&mut other, &folder, "p").unwrap();
    let r = other.store.by_id(&old).unwrap().unwrap();
    assert_eq!((r.kind.as_str(), r.status.as_str()), ("decision", "superseded"));
    assert!(other.store.trace(&new, false, 1).unwrap().iter().any(|s| s.rel == "supersedes" && s.to == old));
}

#[test]
fn only_a_known_record_and_effect_count_as_use() {
    let t = Temp::new();
    let mut e = t.engine();
    let id = decision::record(&mut e, &good(), None).unwrap();
    assert!(decision::used(&e, "nope", "followed", "x", "t").is_err());
    assert!(decision::used(&e, &id, "liked", "x", "t").is_err());
    decision::used(&e, &id, "followed", "kept SQLite", "t").unwrap();
    assert_eq!(e.store.use_count().unwrap(), 1);
}
