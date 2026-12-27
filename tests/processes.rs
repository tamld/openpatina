//! Several processes, and processes with fewer rights, on one data folder.

mod common;

use agent_recall::engine::Engine;
use agent_recall::{decide, import, uses};
use common::{Home, Temp, decision, run, text};
use serde_json::json;

#[test]
fn parallel_processes_lose_nothing() {
    let h = Home::new("parallel");
    let workers: Vec<_> = (0..8)
        .map(|w| {
            let home = h.0.clone();
            std::thread::spawn(move || {
                for batch in 0..5 {
                    let lines: String = (0..60)
                        .map(|i| {
                            json!({"id": format!("{w}-{batch}-{i}"), "title": format!("note{w}x{batch}x{i}")})
                                .to_string()
                                + "\n"
                        })
                        .collect();
                    let o = run(&home, &["add", "--jsonl"], &lines);
                    assert!(o.status.success(), "{}", text(&o));
                }
            })
        })
        .collect();
    workers.into_iter().for_each(|w| w.join().unwrap());
    assert!(text(&run(&h.0, &["status"], "")).contains("records 2400\nnot indexed 0"));
    assert!(text(&run(&h.0, &["ask", "note7x4x59"], "")).contains("7-4-59"));
}

#[test]
fn many_processes_may_start_on_an_empty_folder_at_once() {
    for round in 0..15 {
        let h = Home::new(&format!("first-{round}"));
        let all: Vec<_> = (0..10)
            .map(|i| {
                let home = h.0.clone();
                std::thread::spawn(move || run(&home, &["add", &format!("note {i}")], ""))
            })
            .collect();
        for one in all {
            let o = one.join().unwrap();
            assert!(o.status.success(), "{}", text(&o));
        }
        assert!(text(&run(&h.0, &["status"], "")).contains("records 10\n"));
    }
}

/// Runs `f` in threads that start together, each with its own engine on the same data folder,
/// which takes the same locks as separate processes.
fn together<T: Send>(t: &Temp, n: usize, f: impl Fn(usize, &mut Engine) -> T + Sync) -> Vec<T> {
    let start = std::sync::Barrier::new(n);
    std::thread::scope(|s| {
        let run = |i| {
            let (f, start) = (&f, &start);
            s.spawn(move || {
                let mut e = t.engine();
                start.wait();
                f(i, &mut e)
            })
        };
        (0..n).map(run).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect()
    })
}

#[test]
fn of_many_agents_with_the_same_decision_exactly_one_wins() {
    for _ in 0..10 {
        let t = Temp::new();
        let mine = |i: usize| agent_recall::decision::Decision {
            reason: format!("agent {i}"),
            ..decision("Use SQLite for the queue")
        };
        let done = together(&t, 8, |i, e| decide::record(e, &mine(i), None).map(|r| (i, r.body)));
        let won: Vec<_> = done.into_iter().flatten().collect();
        assert_eq!(won.len(), 1, "more than one agent was told that its decision is stored");
        let kept = t.engine().store.decisions("").unwrap();
        assert!(kept.len() == 1 && kept[0].body.contains(&format!("agent {}", won[0].0)), "the winner was overwritten");
    }
}

#[test]
fn an_import_never_removes_a_decision_that_is_being_written() {
    let t = Temp::new();
    let folder = t.0.join("d");
    std::fs::create_dir_all(&folder).unwrap();
    let folder = folder.canonicalize().unwrap(); // as the program does; removal compares full paths
    // Enough notes that the import is still reading when the decisions arrive.
    for i in 0..400 {
        std::fs::write(folder.join(format!("note{i}.md")), "text ".repeat(400)).unwrap();
    }
    let names = ["alpha", "bravo", "cedar", "delta", "ember", "frost", "grape", "hazel"];
    together(&t, 9, |i, e| {
        for word in names {
            if i == 8 {
                // Checked here, because the next import would repair the damage and hide it.
                assert_eq!(
                    import::import(e, &folder, "").unwrap().removed,
                    0,
                    "a new decision was taken for a removed file"
                );
            } else {
                decide::record(e, &decision(&format!("{word}{i} {}", names[i])), Some(&folder)).ok();
            }
        }
    });
    let files = std::fs::read_dir(&folder)
        .unwrap()
        .filter(|f| f.as_ref().unwrap().file_name().to_string_lossy().starts_with("D-"))
        .count();
    assert!(files >= 8);
    assert_eq!(t.engine().store.decisions("").unwrap().len(), files);
}

#[test]
fn results_reported_while_a_decision_is_replaced_all_survive() {
    for _ in 0..20 {
        let t = Temp::new();
        let folder = t.0.join("d");
        let old = decide::record(&mut t.engine(), &decision("Use SQLite for the queue"), Some(&folder)).unwrap().id;
        together(&t, 8, |i, e| {
            if i == 0 {
                let mut next = decision("Use Redis for the queue");
                (next.supersedes, next.supersedes_reason) = (old.clone(), "was_wrong".into());
                decide::record(e, &next, Some(&folder)).unwrap();
            } else {
                uses::used(e, &old, "failed", &format!("trouble {i}"), "t").unwrap();
            }
        });
        let text = std::fs::read_to_string(folder.join(format!("{old}.md"))).unwrap();
        assert!((1..8).all(|i| text.contains(&format!("trouble {i}"))) && text.contains("was_wrong"), "{text}");
        assert_eq!(text.matches("## History").count(), 1);
    }
}

/// An agent sandbox often lets a program read the data folder but not change it.
#[cfg(unix)]
#[test]
fn searching_works_where_writing_is_not_allowed() {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::process::{Command, Stdio};
    fn protect(dir: &Path, file: u32, folder: u32) {
        std::fs::set_permissions(dir, PermissionsExt::from_mode(0o700)).unwrap();
        for e in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if e.is_dir() {
                protect(&e, file, folder)
            } else {
                std::fs::set_permissions(e, PermissionsExt::from_mode(file)).unwrap()
            }
        }
        std::fs::set_permissions(dir, PermissionsExt::from_mode(folder)).unwrap();
    }
    let h = Home::new("read-only");
    run(&h.0, &["add", "Indexed proxy note"], "");
    run(&h.0, &["status"], "");
    run(&h.0, &["add", "Waiting proxy note"], "");
    // First with nobody else around, then while another session has the store open.
    for other_session in [false, true] {
        let mut other = other_session.then(|| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_recall"))
                .env("RECALL_HOME", &h.0)
                .arg("mcp")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let add = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {"name": "memory_add", "arguments": {"title": "Live proxy note", "body": ""}}});
            writeln!(c.stdin.as_mut().unwrap(), "{add}").unwrap();
            let mut line = String::new();
            std::io::BufRead::read_line(&mut std::io::BufReader::new(c.stdout.as_mut().unwrap()), &mut line).unwrap();
            c
        });
        protect(&h.0, 0o400, 0o500);
        let (answer, write) = (run(&h.0, &["ask", "proxy"], ""), run(&h.0, &["add", "x"], ""));
        protect(&h.0, 0o600, 0o700);
        if let Some(c) = &mut other {
            c.kill().unwrap();
            c.wait().unwrap();
        }
        let answer = text(&answer);
        assert!(answer.contains("Indexed proxy") && answer.contains("Waiting proxy"), "{answer}");
        assert_eq!(answer.contains("Live proxy"), other_session, "{answer}");
        assert!(!write.status.success() && text(&write).contains("not writable"), "{}", text(&write));
    }
}
