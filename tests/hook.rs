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
fn trouble_never_stops_a_request_and_looking_creates_nothing() {
    let h = Home::new("hook-trouble");
    assert_eq!(hook(&h, "Should our server run a web firewall?"), "");
    assert!(!h.0.exists());
    std::fs::create_dir_all(&h.0).unwrap();
    std::fs::write(h.0.join("records.sqlite"), "this is no database, but a file of the same name").unwrap();
    for input in [r#"{"prompt": "web firewall server", "cwd": "/"}"#, "no json", ""] {
        let o = run_in(&std::env::temp_dir(), &h.0, &["hook"], input);
        assert!(o.status.success() && o.stdout.is_empty() && !o.stderr.is_empty(), "{input}: {}", text(&o));
    }
}
