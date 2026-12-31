//! Move a memory through the real command line. Each side has its own data folder.

mod common;
#[path = "transfer/guards.rs"]
mod guards;
use common::{Temp, decision, run_in, text};
use openpatina::engine::Engine;
use openpatina::{decide, uses};
use serde_json::{Value, json};
use std::fs;
use std::process::Output;

fn call(t: &Temp, home: &str, args: &[&str], input: &str) -> Output {
    let dir = t.0.join(home);
    let mut words = vec!["--home", dir.to_str().unwrap()];
    words.extend_from_slice(args);
    run_in(&t.0, &dir, &words, input)
}

fn ok(t: &Temp, home: &str, args: &[&str]) -> String {
    let o = call(t, home, args, "");
    assert!(o.status.success(), "{args:?} {}", text(&o));
    String::from_utf8(o.stdout).unwrap()
}

fn add(t: &Temp, home: &str, rows: &[Value]) {
    let input: String = rows.iter().map(|r| format!("{r}\n")).collect();
    let o = call(t, home, &["add", "--jsonl"], &input);
    assert!(o.status.success(), "{}", text(&o));
}

fn export(t: &Temp, home: &str, file: &str) -> String {
    ok(t, home, &["export", file]);
    fs::read_to_string(t.0.join(file)).unwrap()
}

const TAKE: &[&str] = &["--json", "import", "--jsonl", "move"];

#[test]
fn every_field_and_every_use_survive_in_order() {
    let t = Temp::new();
    let note = json!({"id":"z","kind":"recipe","title":"Tea","body":"a\nb","status":"draft",
        "project":"lab","task":"brew","host":"kettle","source":"book","created":"2001-01-01",
        "tags":["hot","cold"],"links":[{"rel":"mentions","to":"a"}]});
    add(&t, "data", &[note.clone(), json!({"id":"a","title":"Water"})]);
    let mut e = t.engine();
    let old = decide::record(&mut e, &decision("Queue in SQLite"), None).unwrap();
    let mut new = decision("Queue in files");
    new.supersedes = old.id.clone();
    new.supersedes_reason = "expired".into();
    let new = decide::record(&mut e, &new, None).unwrap();
    for effect in uses::EFFECTS.into_iter().chain(["failed", "followed"]) {
        e.store
            .log_use(
                &old.id,
                &uses::Event {
                    day: "2004-02-29".into(),
                    effect: effect.into(),
                    actor: "tester".into(),
                    note: "Same note".into(),
                },
            )
            .unwrap();
    }
    let first = export(&t, "data", "move");
    assert_eq!(first, export(&t, "data", "second"));
    assert!(first.lines().all(|l| serde_json::from_str::<Value>(l).is_ok()));
    let r: Value = serde_json::from_str(&ok(&t, "other", TAKE)).unwrap();
    assert_eq!((r["added"].as_u64(), r["uses"].as_u64()), (Some(4), Some(7)));
    let restored = Engine::open(&t.0.join("other")).unwrap();
    assert_eq!(serde_json::to_value(restored.store.by_id("z").unwrap()).unwrap(), note);
    for id in [&old.id, &new.id] {
        assert_eq!(restored.store.by_id(id).unwrap(), e.store.by_id(id).unwrap());
        assert_eq!(restored.store.history(id).unwrap(), e.store.history(id).unwrap());
    }
    assert_eq!(first, export(&t, "other", "again"));
    assert!(ok(&t, "other", &["ask", "queue"]).contains(&new.id));
    let r: Value = serde_json::from_str(&ok(&t, "other", TAKE)).unwrap();
    assert_eq!(r["skipped"], 4);
    assert_eq!(r["uses"], 0);
    assert_eq!(first, export(&t, "other", "third"));
}

#[test]
fn only_the_requested_project_but_even_its_outgoing_links() {
    let t = Temp::new();
    add(
        &t,
        "data",
        &[
            json!({"id":"one","title":"Tea","project":"p","links":[{"rel":"needs","to":"two"}]}),
            json!({"id":"two","title":"Water","project":"pp"}),
        ],
    );
    ok(&t, "data", &["used", "one", "worked", "hot"]);
    ok(&t, "data", &["used", "two", "failed", "cold"]);
    let o = call(&t, "data", &["export", "move", "--project", "p"], "");
    assert!(o.status.success() && text(&o).contains("one") && text(&o).contains("two"), "{}", text(&o));
    let data = fs::read_to_string(t.0.join("move")).unwrap();
    assert!(data.contains("hot") && !data.contains("cold") && !data.contains("Water"));
    ok(&t, "other", TAKE);
    assert!(ok(&t, "other", &["trace", "one"]).contains("two"));
    assert_eq!(data, export(&t, "other", "again"));
}

#[test]
fn reports_secrets_and_needs_force_to_replace() {
    let t = Temp::new();
    fs::write(t.0.join("move"), "keep").unwrap();
    let o = call(&t, "data", &["export", "move"], "");
    assert!(!o.status.success() && text(&o).contains("--force"), "{}", text(&o));
    assert_eq!(fs::read(t.0.join("move")).unwrap(), b"keep");
    let o = call(&t, "data", &["export", "move", "--force", "--json"], "");
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("secrets are not filtered"));
    serde_json::from_slice::<Value>(&o.stdout).unwrap();
    ok(&t, "other", TAKE);
    assert_eq!(fs::read_to_string(t.0.join("move")).unwrap(), export(&t, "other", "again"));
}

#[test]
fn force_can_replace_a_backup_in_the_home_but_never_the_store() {
    let t = Temp::new();
    ok(&t, "data", &["add", "Water", "--id", "a"]);
    let original = export(&t, "data", "data/move");
    ok(&t, "data", &["export", "data/move", "--force"]);
    assert_eq!(fs::read_to_string(t.0.join("data/move")).unwrap(), original);
    let o = call(&t, "data", &["export", "data/records.sqlite", "--force"], "");
    assert!(!o.status.success());
    assert_eq!(export(&t, "data", "again"), original);
}

#[test]
fn a_misspelled_project_cannot_empty_a_backup() {
    let t = Temp::new();
    ok(&t, "data", &["add", "Water", "--project", "lab"]);
    let original = export(&t, "data", "move");
    let o = call(&t, "data", &["export", "move", "--force", "--project", "lba"], "");
    assert!(!o.status.success() && text(&o).contains("lba"), "{}", text(&o));
    assert_eq!(fs::read_to_string(t.0.join("move")).unwrap(), original);
}

#[test]
fn a_skipped_local_decision_keeps_its_file() {
    let t = Temp::new();
    let mut e = t.engine();
    let one = decide::record(&mut e, &decision("Session folders"), Some(&t.0.join("notes"))).unwrap();
    export(&t, "data", "move");
    ok(&t, "data", TAKE);
    ok(&t, "data", &["used", &one.id, "worked", "Still local"]);
    assert!(fs::read_to_string(one.source).unwrap().contains("Still local"));
}
