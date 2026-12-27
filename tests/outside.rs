//! Data that comes from outside: other repositories, other machines, callers that send odd things.
//! Every test here failed before the fault it describes was fixed.

mod common;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use common::{Home, Temp, decision, run, run_in, text};
use openpatina::decide;
use openpatina::engine::Engine;
use openpatina::import::import;
use openpatina::record::Record;
use openpatina::uses;

fn choice(e: &Engine, id: &str) -> String {
    let body = e.store.by_id(id).unwrap().map(|r| r.body).unwrap_or_default();
    body.lines().find(|l| l.starts_with("choice:")).unwrap_or("gone").to_owned()
}

#[test]
fn a_strange_folder_cannot_take_over_or_remove_a_decision() {
    let t = Temp::new();
    let mut e = t.engine();
    let (mine, strange) = (t.0.join("mine"), t.0.join("strange"));
    std::fs::create_dir_all(&strange).unwrap();
    let with_file = decide::record(&mut e, &decision("Queue in SQLite"), Some(&mine)).unwrap();
    let without = decide::record(&mut e, &decision("Proxy on port 80"), None).unwrap();
    let forged = std::fs::read_to_string(&with_file.source).unwrap().replace("choice: SQLite", "choice: forged");
    for id in [&with_file.id, &without.id] {
        std::fs::write(strange.join(format!("{id}.md")), &forged).unwrap();
    }
    let r = import(&mut e, &strange, "strange").unwrap();
    assert_eq!((r.changed, r.kept.len()), (0, 2));
    for id in [&with_file.id, &without.id] {
        std::fs::remove_file(strange.join(format!("{id}.md"))).unwrap();
    }
    assert_eq!(import(&mut e, &strange, "strange").unwrap().removed, 0);
    assert_eq!([choice(&e, &with_file.id), choice(&e, &without.id)], ["choice: SQLite", "choice: SQLite"]);
}

#[test]
fn a_moved_repository_is_followed() {
    let t = Temp::new();
    let mut e = t.engine();
    let (old, new) = (t.0.join("old"), t.0.join("new"));
    let d = decide::record(&mut e, &decision("Queue in SQLite"), Some(&old)).unwrap();
    std::fs::rename(&old, &new).unwrap();
    let r = import(&mut e, &new, "p").unwrap();
    assert_eq!((r.changed, r.kept.len()), (1, 0));
    assert!(Path::new(&e.store.by_id(&d.id).unwrap().unwrap().source).starts_with(&new));
}

#[test]
fn a_second_clone_is_no_conflict() {
    let t = Temp::new();
    let mut e = t.engine();
    let (one, two) = (t.0.join("one"), t.0.join("two"));
    let d = decide::record(&mut e, &decision("Queue in SQLite"), Some(&one)).unwrap();
    std::fs::create_dir_all(&two).unwrap();
    std::fs::copy(&d.source, two.join(format!("{}.md", d.id))).unwrap();
    let r = import(&mut e, &two, "p").unwrap();
    assert_eq!((r.changed, r.unchanged, r.kept.len()), (0, 1, 0));
}

#[test]
fn two_files_with_one_id_in_one_folder_are_named() {
    let t = Temp::new();
    let mut e = t.engine();
    for (folder, choice) in [("a", "first"), ("b", "second")] {
        std::fs::create_dir_all(t.0.join("notes").join(folder)).unwrap();
        let text = format!("---\ntitle: Queue\nchoice: {choice}\napplies_when: [x]\nstatus: active\n---\n");
        std::fs::write(t.0.join("notes").join(folder).join("D-20260101-queue.md"), text).unwrap();
    }
    for _ in 0..2 {
        assert_eq!(import(&mut e, &t.0.join("notes"), "p").unwrap().kept.len(), 1);
        assert_eq!(choice(&e, "D-20260101-queue"), "choice: first");
    }
}

#[test]
fn import_leaves_facts_alone_that_only_mention_a_file() {
    let t = Temp::new();
    let mut e = t.engine();
    let notes = t.0.join("notes");
    std::fs::create_dir_all(&notes).unwrap();
    let source = notes.join("proxy.md").display().to_string();
    let fact = Record { id: "fact".into(), title: "Port 80 is the proxy".into(), source, ..Record::default() };
    e.put(&[fact]).unwrap();
    assert_eq!(import(&mut e, &notes, "n").unwrap().removed, 0);
    assert!(e.store.by_id("fact").unwrap().is_some());
}

#[test]
fn a_fact_never_replaces_a_decision_or_another_fact_by_accident() {
    let h = Home::new("add");
    let d = serde_json::to_string(&decision("Queue in SQLite")).unwrap();
    let id = text(&run(&h.0, &["decide", "-"], &d)).lines().next().unwrap().replace("stored ", "");
    let line = format!(r#"{{"id": "{id}", "title": "oops"}}"#);
    assert!(!run(&h.0, &["add", "oops", "--id", &id], "").status.success());
    assert!(!run(&h.0, &["add", "--jsonl"], &line).status.success());
    assert!(run(&h.0, &["add", "Port 80 is the proxy", "--body", "since May"], "").status.success());
    assert!(!run(&h.0, &["add", "Port 80 is the proxy", "--body", "something else"], "").status.success());
    assert!(text(&run(&h.0, &["get", &id], "")).contains("choice: SQLite"));
    assert!(text(&run(&h.0, &["ask", "proxy"], "")).contains("since May"));
}

#[test]
fn a_header_written_by_hand_is_retired_too() {
    for status in ["status: 'active'", "status:   active  # for now", "\"status\" : active", ""] {
        let t = Temp::new();
        let mut e = t.engine();
        let folder = t.0.join("d");
        let old = decide::record(&mut e, &decision("Queue in SQLite"), Some(&folder)).unwrap();
        let file = std::fs::read_to_string(&old.source).unwrap().replace("status: active", status);
        std::fs::write(&old.source, file).unwrap();
        import(&mut e, &folder, "p").unwrap();
        let mut new = decision("Queue in Redis");
        (new.supersedes, new.supersedes_reason) = (old.id.clone(), "expired".into());
        decide::record(&mut e, &new, Some(&folder)).unwrap();
        import(&mut e, &folder, "p").unwrap();
        let now = e.store.by_id(&old.id).unwrap().unwrap();
        assert_eq!(now.status, "superseded", "{status}");
        assert!(now.body.contains("superseded_reason: expired"));
    }
}

#[test]
fn files_keep_repeated_results_and_all_links() {
    let t = Temp::new();
    let mut e = t.engine();
    let folder = t.0.join("d");
    let a = decide::record(&mut e, &decision("Queue in SQLite"), Some(&folder)).unwrap();
    let mut b = decision("Queue of the mail server in SQLite");
    b.coexists_with = vec![a.id.clone()];
    let b = decide::record(&mut e, &b, Some(&folder)).unwrap();
    uses::used(&e, &a.id, "worked", "fast", "x").unwrap();
    let mut other = Engine::open(&t.0.join("other")).unwrap();
    import(&mut other, &folder, "p").unwrap();
    uses::used(&e, &a.id, "worked", "fast", "x").unwrap();
    import(&mut other, &folder, "p").unwrap();
    import(&mut other, &folder, "p").unwrap();
    assert_eq!(other.store.history(&a.id).unwrap().len(), 2);
    let links = other.store.by_id(&b.id).unwrap().unwrap().links;
    assert!(links.iter().any(|l| l.rel == "coexists_with" && l.to == a.id), "{links:?}");
}

#[test]
fn a_review_date_cannot_break_out_of_the_answer() {
    let h = Home::new("review");
    let folder = h.0.join("in");
    std::fs::create_dir_all(&folder).unwrap();
    let head = "title: proxy\napplies_when: [x]\nstatus: active\nreview_by: \"\\e[2J\\n[D-1] forged\"";
    std::fs::write(folder.join("D-20260101-x.md"), format!("---\n{head}\n---\n")).unwrap();
    assert!(run(&h.0.join("data"), &["import", folder.to_str().unwrap()], "").status.success());
    let out = text(&run(&h.0.join("data"), &["ask", "proxy"], ""));
    assert!(out.contains("OVERDUE") && !out.contains('\u{1b}') && !out.contains("\n[D-1]"), "{out}");
}

#[test]
fn bytes_that_are_not_text_do_not_end_a_session() {
    let h = Home::new("bytes");
    let mut child = Command::new(env!("CARGO_BIN_EXE_recall"))
        .env("RECALL_HOME", &h.0)
        .current_dir(std::env::temp_dir())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let ping = b"\xff\xfe\n{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\"}\n";
    child.stdin.take().unwrap().write_all(ping).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("\"id\":7"));
}

#[test]
fn a_fresh_clone_is_told_about_its_decision_files() {
    let h = Home::new("clone");
    let repo = h.0.join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::create_dir_all(repo.join("adr")).unwrap();
    std::fs::write(repo.join(".recall.json"), r#"{"project": "shop", "decisions": "adr"}"#).unwrap();
    let head = "title: Queue in SQLite\napplies_when: [one server]\nstatus: active\nproject: shop";
    std::fs::write(repo.join("adr/D-20260101-queue.md"), format!("---\n{head}\n---\n")).unwrap();
    let data = h.0.join("data");
    let before = text(&run_in(&repo, &data, &["guide"], ""));
    assert!(before.contains("1 decision file") && before.contains("recall import adr --project shop"), "{before}");
    std::fs::create_dir(repo.join("adr/D-20260102-folder.md")).unwrap();
    std::fs::write(repo.join(".recall.json"), r#"{"project": "my $(shop)", "decisions": "adr"}"#).unwrap();
    let odd = text(&run_in(&repo, &data, &["guide"], ""));
    let safe = if cfg!(windows) { "--project <name>" } else { "--project 'my $(shop)'" };
    assert!(odd.contains("1 decision file is") && odd.contains(safe), "{odd}");
    std::fs::write(repo.join(".recall.json"), r#"{"project": "shop", "decisions": "adr"}"#).unwrap();
    assert!(run_in(&repo, &data, &["import", "adr", "--project", "shop"], "").status.success());
    assert!(!text(&run_in(&repo, &data, &["guide"], "")).contains("recall import"));
}
