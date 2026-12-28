//! A decision that rests on another one must not look sound after that one was replaced.

mod common;

use common::{Temp, decision};
use openpatina::decide;
use openpatina::decision::Decision;
use openpatina::engine::Engine;
use openpatina::import::import;
use openpatina::record::Scope;
use openpatina::{brief, project::Project, view};

const NETWORK: &str = "Keep one flat network";
const PROXY: &str = "Publish services through the tunnel";
const LOGIN: &str = "Ask for a second factor at the gateway";

fn store(e: &mut Engine, title: &str, because_of: &[&str]) -> String {
    let d = Decision {
        project: "lab".into(),
        because_of: because_of.iter().map(|id| (*id).to_owned()).collect(),
        ..decision(title)
    };
    decide::record(e, &d, None).unwrap().id
}

fn replace(e: &mut Engine, old: &str, title: &str, why: &str) -> String {
    let d =
        Decision { project: "lab".into(), supersedes: old.into(), supersedes_reason: why.into(), ..decision(title) };
    decide::record(e, &d, None).unwrap().id
}

/// Status and warnings of the decision with this title, as every reader gets them.
fn seen(e: &Engine, title: &str) -> (String, Vec<String>) {
    let scope = Scope::default();
    let v = view::view(e, e.ask_from("lab", title, &scope, 10).unwrap(), &scope).unwrap();
    let item = v.decisions.into_iter().find(|d| d.title == title).unwrap();
    (item.status, item.warnings)
}

#[test]
fn a_replaced_cause_is_named_with_its_reason_and_the_decision_stays_active() {
    for (why, words) in [("expired", "its conditions ended"), ("was_wrong", "it was never right")] {
        let t = Temp::new();
        let mut e = t.engine();
        let cause = store(&mut e, NETWORK, &[]);
        store(&mut e, PROXY, &[&cause]);
        assert_eq!(seen(&e, PROXY), ("active".into(), vec![]), "no alarm while the cause holds");
        let new = replace(&mut e, &cause, "Split guests from servers", why);
        let (status, warnings) = seen(&e, PROXY);
        assert_eq!((status.as_str(), warnings.len()), ("active", 1), "{warnings:?}");
        for part in ["CAUSE REPLACED", &cause, &new, words] {
            assert!(warnings[0].contains(part), "{part} missing in {warnings:?}");
        }
    }
}

#[test]
fn a_cause_further_up_counts_and_only_the_nearest_replaced_one_is_named() {
    let t = Temp::new();
    let mut e = t.engine();
    let top = store(&mut e, NETWORK, &[]);
    let middle = store(&mut e, PROXY, &[&top]);
    store(&mut e, LOGIN, &[&middle]);
    replace(&mut e, &top, "Split guests from servers", "expired");
    let warnings = seen(&e, LOGIN).1;
    assert!(warnings.len() == 1 && warnings[0].contains(&top), "{warnings:?}");
    replace(&mut e, &middle, "Open one port on the router", "expired");
    let warnings = seen(&e, LOGIN).1;
    assert!(warnings.len() == 1 && warnings[0].contains(&middle), "{warnings:?}");
}

#[test]
fn of_several_causes_only_the_replaced_ones_are_named_and_the_list_stays_short() {
    let t = Temp::new();
    let mut e = t.engine();
    let names = ["alpha", "bravo", "carbon", "delta", "ember"];
    let causes: Vec<String> = names.iter().map(|n| store(&mut e, &format!("Choose {n} for {n}"), &[])).collect();
    store(&mut e, LOGIN, &causes.iter().map(String::as_str).collect::<Vec<_>>());
    replace(&mut e, &causes[1], "Drop it all", "expired");
    let warnings = seen(&e, LOGIN).1;
    assert!(warnings.len() == 1 && warnings[0].contains(&causes[1]), "{warnings:?}");
    for (n, new) in [(0, "Paint it green"), (2, "Move upstairs"), (3, "Sell both cars"), (4, "Learn to swim")] {
        replace(&mut e, &causes[n], new, "expired");
    }
    let warnings = seen(&e, LOGIN).1;
    assert!(warnings.len() == 4 && warnings[3].contains("2 more"), "{warnings:?}");
}

#[test]
fn a_cause_must_be_an_active_decision_and_not_the_one_being_replaced() {
    let t = Temp::new();
    let mut e = t.engine();
    let old = store(&mut e, NETWORK, &[]);
    let with = |because_of: &str, supersedes: &str| Decision {
        project: "lab".into(),
        because_of: vec![because_of.into()],
        supersedes: supersedes.into(),
        supersedes_reason: if supersedes.is_empty() { "" } else { "expired" }.into(),
        ..decision(PROXY)
    };
    let mut refused = |d: &Decision| decide::record(&mut e, d, None).unwrap_err().to_string();
    assert!(refused(&with("D-20260101-nothing", "")).contains("D-20260101-nothing"));
    assert!(refused(&with(" ", "")).contains("because_of"));
    assert!(refused(&with(&old, &old)).contains("because_of"));
    let new = replace(&mut e, &old, "Split guests from servers", "expired");
    let why = decide::record(&mut e, &with(&old, ""), None).unwrap_err().to_string();
    assert!(why.contains(&new), "the reader is led to the newer one: {why}");
}

#[test]
fn files_alone_bring_the_warning_back_and_a_loop_in_them_ends() {
    let t = Temp::new();
    let mut e = t.engine();
    let folder = t.0.join("decisions");
    let keep = |e: &mut Engine, d: Decision| {
        decide::record(e, &Decision { project: "lab".into(), ..d }, Some(&folder)).unwrap().id
    };
    let cause = keep(&mut e, decision(NETWORK));
    let child = keep(&mut e, Decision { because_of: vec![cause.clone()], ..decision(PROXY) });
    // By hand somebody can write what `decide` refuses: the cause rests on what it caused.
    let path = folder.join(format!("{cause}.md"));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replacen("\n---\n", &format!("\nbecause_of:\n- {child}\n---\n"), 1)).unwrap();
    import(&mut e, &folder, "lab").unwrap();
    assert!(seen(&e, PROXY).1.is_empty());
    let next = Decision { supersedes: cause.clone(), supersedes_reason: "expired".into(), ..decision("Split guests") };
    keep(&mut e, next);
    let mut other = Engine::open(&t.0.join("other")).unwrap();
    import(&mut other, &folder, "lab").unwrap();
    for e in [&e, &other] {
        let warnings = seen(e, PROXY).1;
        assert!(warnings.len() == 1 && warnings[0].contains(&cause), "{warnings:?}");
    }
}

#[test]
fn the_brief_counts_decisions_whose_cause_was_replaced() {
    let t = Temp::new();
    let mut e = t.engine();
    let here = Project { name: "lab".into(), root: t.0.clone(), decisions: None };
    let cause = store(&mut e, NETWORK, &[]);
    let child = store(&mut e, PROXY, &[&cause]);
    assert!(!brief::at(&t.0.join("data"), Some(&here)).unwrap().contains("cause was replaced"));
    replace(&mut e, &cause, "Split guests from servers", "expired");
    let text = brief::at(&t.0.join("data"), Some(&here)).unwrap();
    assert!(text.contains(&format!("cause was replaced: 1\n    {child}")), "{text}");
}
