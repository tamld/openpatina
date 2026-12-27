//! Several processes, and processes with fewer rights, on one data folder.

mod common;

use agent_recall::{decide, uses};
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

/// The system frees the lock when a process dies, but a process can also hang.
#[test]
fn searching_goes_on_while_a_hanging_process_holds_the_lock() {
    let t = Temp::new();
    let mut e = t.engine();
    let id = decide::record(&mut e, &decision("Use SQLite for the queue"), None).unwrap().id;
    let held = e.exclusive().unwrap();
    let o = run(&t.0.join("data"), &["ask", "queue"], "");
    assert!(o.status.success() && text(&o).contains(&id));
    drop(held);
    uses::used(&e, &id, "worked", "fine", "t").unwrap();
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
