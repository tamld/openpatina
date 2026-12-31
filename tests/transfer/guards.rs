use super::*;
use rusqlite::Connection;

#[test]
fn a_late_link_conflict_rolls_back_records_and_history() {
    let t = Temp::new();
    let mut last = json!({"id":"z-last","title":"Tea","links":[{"rel":"needs","to":"water"}]});
    let first = json!({"id":"a","title":"Milk"});
    add(&t, "data", &[first.clone(), json!({"id":"b","title":"Sugar"}), last.clone()]);
    ok(&t, "data", &["used", "a", "worked", "Fine"]);
    export(&t, "data", "move");
    last["links"][0]["to"] = json!("ice");
    add(&t, "other", &[first, last]);
    let before = export(&t, "other", "before");
    let o = call(&t, "other", TAKE, "");
    let reply: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(!o.status.success() && reply["error"]["code"] == "conflict" && text(&o).contains("z-last"), "{}", text(&o));
    assert_eq!(before, export(&t, "other", "after"));
}

#[test]
fn a_failed_use_insert_rolls_back_the_record() {
    let t = Temp::new();
    add(&t, "data", &[json!({"id":"a","title":"Milk"})]);
    ok(&t, "data", &["used", "a", "worked", "Fine"]);
    export(&t, "data", "move");
    ok(&t, "other", &["status"]);
    let db = Connection::open(t.0.join("other/records.sqlite")).unwrap();
    db.execute_batch("CREATE TRIGGER stop BEFORE INSERT ON uses BEGIN SELECT RAISE(ABORT,'stop here'); END;").unwrap();
    let o = call(&t, "other", TAKE, "");
    assert!(!o.status.success() && text(&o).contains("stop here"), "{}", text(&o));
    assert!(ok(&t, "other", &["status"]).contains("records 0\n"));
}

#[test]
fn reject_bad_files_before_creating_the_destination() {
    let t = Temp::new();
    add(&t, "data", &[json!({"id":"a","title":"Milk"})]);
    ok(&t, "data", &["used", "a", "worked", "Fine"]);
    let full = export(&t, "data", "good");
    let end = full.trim_end().rfind('\n').unwrap() + 1;
    let future = full.replacen(r#""version":1"#, r#""version":99"#, 1);
    assert_ne!(full, future);
    for bad in [
        future,
        full[..end].into(),
        full[..full.len() - 1].into(),
        full[..end - 4].into(),
        full.replace("worked", "oops"),
        full.replace("Milk", "Milk\n"),
        format!("{full}{{}}\n"),
        format!("{}{}", full.lines().next().unwrap().to_string() + "\n", &full[end..]),
    ] {
        fs::write(t.0.join("move"), bad).unwrap();
        let o = call(&t, "other", TAKE, "");
        assert!(!o.status.success() && !t.0.join("other").exists(), "{}", text(&o));
    }
}

#[test]
fn a_transferred_path_cannot_edit_a_local_file() {
    let t = Temp::new();
    let mut e = t.engine();
    let one = decide::record(&mut e, &decision("Queue in SQLite"), Some(&t.0.join("notes"))).unwrap();
    let original = fs::read(&one.source).unwrap();
    let data = export(&t, "data", "move");
    ok(&t, "other", TAKE);
    assert_eq!(data, export(&t, "other", "again"));
    ok(&t, "other", &["used", &one.id, "failed", "Slow"]);
    let mut other = Engine::open(&t.0.join("other")).unwrap();
    let mut new = decision("Queue in files");
    new.supersedes = one.id.clone();
    new.supersedes_reason = "expired".into();
    decide::record(&mut other, &new, None).unwrap();
    ok(&t, "other", &["used", &one.id, "worked", "Test"]);
    assert_eq!(fs::read(&one.source).unwrap(), original);
    fs::remove_file(&one.source).unwrap();
    ok(&t, "other", &["import", "notes"]);
    assert!(ok(&t, "other", &["get", &one.id]).contains("superseded"));
}

#[test]
fn repeated_and_local_uses_are_counted_separately() {
    let t = Temp::new();
    for side in ["data", "other"] {
        add(&t, side, &[json!({"id":"a","title":"Milk","created":"2000-02-01"})]);
        ok(&t, side, &["used", "a", "failed", "Slow"]);
    }
    ok(&t, "data", &["used", "a", "failed", "Slow"]);
    ok(&t, "other", &["used", "a", "failed", "Fast"]);
    export(&t, "data", "move");
    ok(&t, "other", TAKE);
    ok(&t, "other", TAKE);
    let other = Engine::open(&t.0.join("other")).unwrap();
    let history = other.store.history("a").unwrap();
    assert_eq!(history.iter().map(|u| u.note.as_str()).collect::<Vec<_>>(), ["Slow", "Fast", "Slow"]);
}

#[test]
fn uses_survive_removal_without_bringing_back_the_record() {
    let t = Temp::new();
    add(&t, "data", &[json!({"id":"a","title":"Milk"})]);
    ok(&t, "data", &["used", "a", "worked", "Fine"]);
    ok(&t, "data", &["rm", "a"]);
    let data = export(&t, "data", "move");
    assert!(data.contains("Fine") && !data.contains("Milk"));
    ok(&t, "other", TAKE);
    ok(&t, "other", TAKE);
    assert_eq!(data, export(&t, "other", "again"));
    assert!(ok(&t, "other", &["status"]).contains("records 0\nnot indexed 0\nreported uses 1"));
}

#[test]
fn a_snapshot_includes_the_wal_and_never_mixes_commits() {
    let t = Temp::new();
    add(&t, "data", &[json!({"id":"a","title":"Milk"})]);
    let db = Connection::open(t.0.join("data/records.sqlite")).unwrap();
    let write = |n: usize| {
        db.execute_batch(&format!(
            "BEGIN;
            UPDATE records SET body='{n}';
            DELETE FROM links; INSERT INTO links VALUES ('a','needs','{n}');
            DELETE FROM uses; INSERT INTO uses VALUES ('2000-01-01','a','worked','{n}','tester');
            COMMIT;"
        ))
        .unwrap();
    };
    write(1);
    assert!(t.0.join("data/records.sqlite-wal").exists());
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_recall"))
        .current_dir(&t.0)
        .arg("--home")
        .arg(t.0.join("data"))
        .args(["export", "move"])
        .spawn()
        .unwrap();
    let mut n = 1;
    while child.try_wait().unwrap().is_none() {
        n += 1;
        write(n);
    }
    assert!(child.wait().unwrap().success());
    ok(&t, "other", TAKE);
    let other = Engine::open(&t.0.join("other")).unwrap();
    let a = other.store.by_id("a").unwrap().unwrap();
    assert!(!a.body.is_empty());
    assert_eq!(a.body, a.links[0].to);
    assert_eq!(a.body, other.store.history("a").unwrap()[0].note);
}
