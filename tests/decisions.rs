//! What makes a decision acceptable, and what happens when it is replaced.

mod common;

use agent_recall::decide;
use agent_recall::decision::Decision;
use agent_recall::engine::Engine;
use agent_recall::import::import;
use agent_recall::record::{Record, Scope};
use agent_recall::uses;
use common::{Temp, decision};

const QUEUE: &str = "Use SQLite for the queue";

#[test]
fn a_decision_without_context_is_refused_with_every_reason() {
    let t = Temp::new();
    let mut e = t.engine();
    let bad = Decision {
        applies_when: vec![],
        trade_off: " ".into(),
        rejected: vec![],
        decided_by: "owner".into(),
        supersedes: "x".into(),
        ..decision(QUEUE)
    };
    let why = decide::record(&mut e, &bad, None).unwrap_err().to_string();
    for part in ["applies_when", "trade_off", "rejected", "owner:", "supersedes_reason"] {
        assert!(why.contains(part), "{part} missing in: {why}");
    }
    assert_eq!(e.store.count().unwrap(), 0);
}

#[test]
fn a_new_decision_retires_the_old_one_in_store_and_file() {
    let t = Temp::new();
    let mut e = t.engine();
    let folder = t.0.join("decisions");
    let old = decide::record(&mut e, &decision(QUEUE), Some(&folder)).unwrap().id;
    let next = Decision {
        supersedes: old.clone(),
        supersedes_reason: "expired".into(),
        ..decision("Use Redis for the queue")
    };
    let new = decide::record(&mut e, &next, Some(&folder)).unwrap().id;
    assert_eq!(e.store.by_id(&old).unwrap().unwrap().status, "superseded");
    let text = std::fs::read_to_string(folder.join(format!("{old}.md"))).unwrap();
    assert!(text.contains(&format!("superseded_by: {new}\nsuperseded_reason: expired")), "{text}");
    assert_eq!(e.store.replaced_by(&old).unwrap(), Some(new.clone()));
    let again = Decision { title: "Use files for the queue".into(), ..next };
    assert!(decide::record(&mut e, &again, None).unwrap_err().to_string().contains(&new), "replaced twice");
    uses::used(&e, &new, "failed", "Redis lost\n  jobs after a restart", "tester (1)").unwrap();
    uses::used(&e, &new, "followed", "kept it", "tester").unwrap();
    // The files alone must give the same memory back, also the results, and only once.
    let mut other = Engine::open(&t.0.join("other")).unwrap();
    for _ in 0..2 {
        import(&mut other, &folder, "p").unwrap();
        let r = other.store.by_id(&old).unwrap().unwrap();
        assert_eq!((r.kind.as_str(), r.status.as_str()), ("decision", "superseded"));
        assert!(other.store.trace(&new, false, 1).unwrap().iter().any(|s| s.rel == "supersedes" && s.to == old));
        let history = other.store.history(&new).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(
            (history[0].effect.as_str(), history[0].note.as_str()),
            ("failed", "Redis lost jobs after a restart")
        );
    }
}

#[test]
fn only_a_known_record_and_effect_count_as_use() {
    let t = Temp::new();
    let mut e = t.engine();
    let id = decide::record(&mut e, &decision(QUEUE), None).unwrap().id;
    assert!(uses::used(&e, "nope", "followed", "x", "t").is_err());
    assert!(uses::used(&e, &id, "liked", "x", "t").is_err());
    assert!(uses::used(&e, &id, "followed", " \n ", "t").is_err());
    uses::used(&e, &id, "followed", "kept SQLite", "t").unwrap();
    assert_eq!(e.store.use_counts().unwrap(), [("followed".to_owned(), 1)]);
}

/// Pairs of titles; the rejected option of every first one is Redis.
#[test]
fn a_second_decision_on_the_same_subject_is_questioned() {
    let same = [
        ("Use SQLite for the queue", "Use Redis for the queue"),
        ("Run the homelab without a WAF", "Install a WAF in the homelab"),
        ("Keep backups for 30 days", "Keep backups for one year"),
        ("Turn off prompt caching", "Turn on prompt caching"),
        ("Deploy with Ansible", "Deploy with shell scripts instead of Ansible"),
    ];
    let other = [
        ("Use SQLite for the queue", "Use Rust for the command line"),
        ("Use SQLite for the queue", "Use SQLite for the photo catalogue"),
        ("Keep backups for 30 days", "Keep logs for 30 days"),
        ("Turn off prompt caching", "Turn on two factor login"),
        ("Run the proxy on port 8080", "Run the database in a container"),
    ];
    for (pairs, expected) in [(same, true), (other, false)] {
        for (a, b) in pairs {
            let t = Temp::new();
            let mut e = t.engine();
            let id = decide::record(&mut e, &decision(a), None).unwrap().id;
            let second = decide::record(&mut e, &decision(b), None);
            assert_eq!(second.is_err(), expected, "{a} / {b}");
            if let Err(why) = second {
                assert!(why.to_string().contains(&id) && why.to_string().contains("coexists_with"));
                let both = Decision { coexists_with: vec![id], ..decision(b) };
                decide::record(&mut e, &both, None).unwrap();
            }
        }
    }
}

#[test]
fn a_replaced_decision_that_matches_best_stays_in_the_answer_but_comes_last() {
    let t = Temp::new();
    let mut e = t.engine();
    let first = Decision { project: "p".into(), ..decision("Use SQLite for the billing queue") };
    let old = decide::record(&mut e, &first, None).unwrap().id;
    let next = Decision { supersedes: old.clone(), supersedes_reason: "expired".into(), ..first };
    // The new title shares no word with the question, so only the old decision can lead to it.
    decide::record(&mut e, &Decision { title: "Store jobs in Redis".into(), ..next }, None).unwrap();
    let note = |i| Record {
        id: format!("n{i}"),
        title: format!("Printer {i}"),
        body: "waiting queue".into(),
        ..Record::default()
    };
    e.put(&(0..20).map(note).collect::<Vec<_>>()).unwrap();
    for here in ["", "p"] {
        let hits = e.ask_from(here, "billing queue sqlite", &Scope::default(), 5).unwrap().hits;
        assert_eq!((hits.len(), hits[4].1.id.as_str()), (5, old.as_str()), "asked from '{here}'");
    }
}
