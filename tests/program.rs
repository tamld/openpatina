//! The real program, as an agent meets it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

struct Home(PathBuf);
impl Home {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("recall-program-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(home: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_recall"))
        .env("RECALL_HOME", home)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn an_agent_can_learn_the_tool_from_the_tool() {
    let h = Home::new("guide");
    let guide = text(&run(&h.0, &["guide"], ""));
    for command in ["ask", "get", "trace", "decide", "add", "used"] {
        assert!(guide.contains(command));
        let help = text(&run(&h.0, &[command, "--help"], ""));
        assert!(help.contains("Usage: recall"), "{command}");
    }
    assert!(!h.0.exists(), "reading the instructions must not create data");
}

#[test]
fn the_printed_example_is_accepted_and_found_with_its_conditions() {
    let h = Home::new("example");
    let example = text(&run(&h.0, &["decide", "--example"], ""));
    let stored = run(&h.0, &["--json", "decide"], &example);
    assert!(stored.status.success(), "{}", text(&stored));
    let id = serde_json::from_slice::<Value>(&stored.stdout).unwrap()["id"].as_str().unwrap().to_owned();
    let answer = text(&run(&h.0, &["ask", "job", "queue"], ""));
    assert!(answer.contains(&id) && answer.contains("Fewer than 100 jobs") && answer.contains("DECISIONS"));
}

#[test]
fn errors_fail_and_say_what_to_do() {
    let h = Home::new("errors");
    for (args, input, hint) in [
        (vec!["get", "nope"], "", "recall ask"),
        (vec!["decide"], "{}", "applies_when"),
        (vec!["decide"], "not json", "--example"),
        (vec!["add", "--jsonl"], "{\"title\":\"ok\"}\n{\"titel\":\"x\"}", "line 2"),
        (vec!["add", "x", "--kind", "decision"], "", "recall decide"),
        (vec!["import", "/no/such/folder"], "", "/no/such/folder"),
    ] {
        let o = run(&h.0, &args, input);
        assert!(!o.status.success() && text(&o).contains(hint), "{args:?}: {}", text(&o));
    }
    assert!(text(&run(&h.0, &["status"], "")).contains("records 0"), "a refused batch must store nothing");
}

#[test]
fn an_mcp_session_works_from_start_to_end() {
    let h = Home::new("mcp");
    let call = |id: u32, name: &str, args: Value| {
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}})
            .to_string()
    };
    let input = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "clientInfo": {"name": "t"}}}).to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}).to_string(),
        call(3, "memory_add", json!({"title": "Port 8080 is the proxy", "body": "LAN only", "project": "lab"})),
        call(4, "memory_ask", json!({"words": "proxy port", "project": "lab"})),
        call(5, "decision_record", json!({"title": "x"})),
        "broken".into(),
        json!({"jsonrpc": "2.0", "id": 6, "method": "ping"}).to_string(),
    ]
    .join("\n");
    let out = run(&h.0, &["mcp"], &input);
    let r: Vec<Value> =
        String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(r.len(), 7, "one reply per request, none for a notification");
    assert_eq!(r[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(r[1]["result"]["tools"].as_array().unwrap().len(), 6);
    assert!(r[3]["result"]["content"][0]["text"].as_str().unwrap().contains("Port 8080 is the proxy"));
    assert_eq!(r[4]["result"]["isError"], true);
    assert_eq!(r[5]["error"]["code"], -32700);
    assert_eq!(r[6]["result"], json!({}));
}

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
