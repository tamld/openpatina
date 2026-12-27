//! Behaviour of the library. Each test names the promise it protects.

mod common;

use std::time::Duration;

use agent_recall::engine::Engine;
use agent_recall::import::import;
use agent_recall::record::{Link, Record, Scope};
use common::Temp;

fn rec(id: &str, title: &str, body: &str) -> Record {
    Record { id: id.into(), kind: "knowledge".into(), title: title.into(), body: body.into(), ..Record::default() }
}

fn ids(e: &Engine, words: &str, scope: &Scope) -> Vec<String> {
    e.ask(words, scope, 10).unwrap().hits.into_iter().map(|(_, r)| r.id).collect()
}

fn all() -> Scope {
    Scope::default()
}

#[test]
fn a_write_is_found_at_once_before_and_after_indexing() {
    let t = Temp::new();
    let mut e = t.engine();
    e.put(&[rec("a", "Firewall rules", "deny by default")]).unwrap();
    assert_eq!(e.search.position().unwrap(), 0, "a small write must not pay for the index");
    assert_eq!(ids(&e, "firewall", &all()), ["a"]);
    assert_eq!(e.refresh(Duration::from_secs(10)).unwrap(), 0);
    assert_eq!(ids(&e, "firewall", &all()), ["a"]);
}

#[test]
fn indexed_and_new_records_rank_by_the_same_score() {
    let t = Temp::new();
    let mut e = t.engine();
    let filler: Vec<_> = (0..50).map(|i| rec(&format!("f{i}"), "Other note", "some words about routers")).collect();
    e.put(&filler).unwrap();
    e.put(&[rec("old", "Proxy timeout", "raise the limit")]).unwrap();
    e.refresh(Duration::from_secs(10)).unwrap();
    e.put(&[rec("new", "Proxy timeout", "raise the limit")]).unwrap();
    let hits = e.ask("proxy timeout", &all(), 5).unwrap().hits;
    assert_eq!(hits.len(), 2);
    let (a, b) = (hits[0].0, hits[1].0);
    assert!((a - b).abs() / a < 0.03, "scores differ: {a} {b}");
}

#[test]
fn a_changed_record_is_found_only_by_its_new_text() {
    let t = Temp::new();
    let mut e = t.engine();
    e.put(&[rec("a", "Alpha", "apple")]).unwrap();
    e.refresh(Duration::from_secs(10)).unwrap();
    e.put(&[rec("a", "Alpha", "banana")]).unwrap();
    for _ in 0..2 {
        assert!(ids(&e, "apple", &all()).is_empty());
        assert_eq!(ids(&e, "banana", &all()), ["a"]);
        e.refresh(Duration::from_secs(10)).unwrap();
    }
    assert!(e.store.delete("a").unwrap());
    assert!(!e.store.delete("a").unwrap(), "already deleted");
    assert!(ids(&e, "banana", &all()).is_empty());
    e.refresh(Duration::from_secs(10)).unwrap();
    assert!(ids(&e, "banana", &all()).is_empty());
}

#[test]
fn scope_limits_indexed_and_new_records() {
    let t = Temp::new();
    let mut e = t.engine();
    let on = |id: &str, project: &str| Record { project: project.into(), ..rec(id, "Backup plan", "nightly") };
    e.put(&[on("a", "web"), on("b", "lab")]).unwrap();
    let lab = Scope { project: "lab".into(), ..all() };
    assert_eq!(ids(&e, "backup", &lab), ["b"]);
    e.refresh(Duration::from_secs(10)).unwrap();
    assert_eq!(ids(&e, "backup", &lab), ["b"]);
    assert!(ids(&e, "backup", &Scope { host: "x".into(), ..all() }).is_empty());
}

#[test]
fn vietnamese_matches_with_and_without_marks() {
    let t = Temp::new();
    let mut e = t.engine();
    e.put(&[rec("a", "Cấu hình đường truyền", "mạng nội bộ")]).unwrap();
    assert_eq!(ids(&e, "cau hinh duong truyen", &all()), ["a"]);
    assert_eq!(ids(&e, "đường truyền", &all()), ["a"]);
}

#[test]
fn odd_questions_do_not_fail() {
    let t = Temp::new();
    let mut e = t.engine();
    e.put(&[rec("a", "Alpha", "x")]).unwrap();
    for q in ["", "   ", "the of", "\"", "a:b AND (", "*", "🙂", &"word ".repeat(5000)] {
        e.ask(q, &all(), 5).unwrap();
    }
}

#[test]
fn trace_walks_both_ways_and_survives_a_circle() {
    let t = Temp::new();
    let mut e = t.engine();
    let to =
        |id: &str, to: &str| Record { links: vec![Link { rel: "links".into(), to: to.into() }], ..rec(id, id, "") };
    e.put(&[to("a", "b"), to("b", "c"), to("c", "a")]).unwrap();
    let walk =
        |back| e.store.trace("a", back, 9).unwrap().into_iter().map(|s| (s.depth, s.from, s.to)).collect::<Vec<_>>();
    let s = |d, f: &str, t: &str| (d, f.to_owned(), t.to_owned());
    assert_eq!(walk(false), [s(1, "a", "b"), s(2, "b", "c"), s(3, "c", "a")]);
    assert_eq!(walk(true), [s(1, "c", "a"), s(2, "b", "c"), s(3, "a", "b")]);
}

#[test]
fn import_mirrors_a_folder() {
    let t = Temp::new();
    let mut e = t.engine();
    let notes = t.0.join("notes");
    std::fs::create_dir_all(notes.join("sub")).unwrap();
    std::fs::create_dir_all(notes.join(".git")).unwrap();
    let write = |name: &str, text: &str| std::fs::write(notes.join(name), text).unwrap();
    write("one.md", "---\ntitle: First\ntags: [net, dns]\nepistemic_status: validated\n---\nSee [[two]] and [[none]].");
    write("sub/two.md", "plain text");
    write("bad.md", "---\ntitle: a: b: c\n---\nstill readable");
    write(".git/x.md", "hidden");
    let r = import(&mut e, &notes, "n").unwrap();
    assert_eq!((r.changed, r.unchanged, r.removed, r.bad_header.len()), (3, 0, 0, 1));
    let one = e.store.by_id("n:one.md").unwrap().unwrap();
    assert_eq!((one.title.as_str(), one.status.as_str(), one.tags.len()), ("First", "validated", 2));
    assert_eq!(one.links, [Link { rel: "links".into(), to: "n:sub/two.md".into() }]);
    assert_eq!(ids(&e, "readable", &all()), ["n:bad.md"]);
    e.put(&[rec("mine", "Not from a file", "")]).unwrap();
    std::fs::remove_file(notes.join("sub/two.md")).unwrap();
    write("one.md", "changed");
    let r = import(&mut e, &notes, "n").unwrap();
    assert_eq!((r.changed, r.unchanged, r.removed), (1, 1, 1));
    assert!(e.store.by_id("mine").unwrap().is_some());
}
