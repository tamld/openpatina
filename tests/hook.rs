//! The hook runs before every request of a user, so it must be useful, quiet and harmless.

mod common;

use common::{Home, run, run_in, text};
use serde_json::{Value, json};

fn decide(h: &Home, title: &str) {
    let d = json!({"title": title, "choice": title, "reason": "r", "trade_off": "t", "applies_when": ["w"],
        "rejected": [{"option": "o", "why_not": "n"}], "evidence": ["e"], "decided_by": "agent", "project": "lab"});
    let o = run(&h.0, &["decide"], &d.to_string());
    assert!(o.status.success(), "{}", text(&o));
}

fn hook(h: &Home, prompt: &str) -> String {
    let o = run(&h.0, &["hook"], &json!({"prompt": prompt, "cwd": "/", "session_id": "x"}).to_string());
    assert!(o.status.success(), "{}", text(&o));
    String::from_utf8(o.stdout).unwrap()
}

#[test]
fn a_fitting_decision_arrives_and_everything_else_stays_silent() {
    let h = Home::new("hook-fit");
    decide(&h, "Run the server without a web firewall");
    decide(&h, "Give internal dashboards ports from 18600");
    let v: Value = serde_json::from_str(&hook(&h, "Should our server run a web firewall?")).unwrap();
    assert_eq!(v["hookSpecificOutput"]["hookEventName"], "UserPromptSubmit");
    let context = v["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    assert!(context.contains("without a web firewall") && !context.contains("18600"), "{context}");
    decide(&h, "Keep the largest model for hard reasoning and wait until the provider answers calls again");
    assert!(hook(&h, "Which model for hard reasoning?").contains("largest model"), "a long title must not hide it");
    for other in ["Which port does SSH use by default?", "Fix the typo in the README", "ok", ""] {
        assert_eq!(hook(&h, other), "", "{other}");
    }
}

#[test]
fn trouble_never_stops_a_request_but_is_said_and_looking_creates_nothing() {
    let h = Home::new("hook-trouble");
    assert_eq!(hook(&h, "Should our server run a web firewall?"), "");
    assert!(!h.0.exists());
    std::fs::create_dir_all(&h.0).unwrap();
    std::fs::write(h.0.join("records.sqlite"), "this is no database, but a file of the same name").unwrap();
    for input in [r#"{"prompt": "web firewall server", "cwd": "/"}"#, "no json", ""] {
        let o = run_in(&std::env::temp_dir(), &h.0, &["hook"], input);
        assert!(o.status.success() && !o.stderr.is_empty(), "{input}: {}", text(&o));
        let v: Value = serde_json::from_slice(&o.stdout).unwrap();
        assert!(v["systemMessage"].as_str().unwrap().contains("in trouble"), "{v}");
        assert!(
            v.get("hookSpecificOutput").is_none() && v.get("decision").is_none(),
            "it must not look like an answer: {v}"
        );
    }
}

#[test]
fn a_path_through_the_folder_of_the_user_does_not_call_up_a_decision_that_names_them() {
    let h = Home::new("hook-home");
    decide(&h, "Let anna.lee read the reports");
    let home = std::env::temp_dir().join("users").join("anna.lee");
    let hook = |prompt: String| {
        let input = json!({"prompt": prompt, "cwd": "/"}).to_string();
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_recall"))
            .env("RECALL_HOME", &h.0)
            .env(if cfg!(windows) { "USERPROFILE" } else { "HOME" }, &home)
            .arg("hook")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), input.as_bytes()).unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    };
    assert_eq!(hook(format!("Open the output file {}", home.join("tasks").join("b1.output").display())), "");
    assert!(hook("May anna.lee see the reports?".into()).contains("Let anna.lee read the reports"));
}

#[test]
fn an_mcp_server_with_a_broken_memory_fails_to_start_instead_of_looking_empty() {
    let h = Home::new("mcp-trouble");
    std::fs::create_dir_all(&h.0).unwrap();
    std::fs::write(h.0.join("records.sqlite"), "this is no database, but a file of the same name").unwrap();
    let start = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}).to_string();
    let o = run_in(&std::env::temp_dir(), &h.0, &["mcp"], &format!("{start}\n"));
    assert!(!o.status.success() && o.stdout.is_empty() && !o.stderr.is_empty(), "{}", text(&o));
}
