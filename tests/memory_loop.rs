//! The whole loop, told with one story: a server without a web application firewall (WAF)
//! because it lacks memory, then more memory, then the WAF, then trouble with it.

mod common;

use std::path::Path;

use common::{Home, run_in, text};
use serde_json::{Value, json};

fn project(h: &Home) -> std::path::PathBuf {
    let dir = h.0.join("lab");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::write(dir.join(".recall.json"), r#"{"project": "homelab", "decisions": "docs/decisions"}"#).unwrap();
    dir
}

fn waf(title: &str, when: &str, extra: &Value) -> String {
    let mut d = json!({"title": title, "choice": title, "reason": "Memory", "trade_off": "Some",
        "applies_when": [{"when": when, "check": "free -g"}], "rejected": [{"option": "The other way", "why_not": "Memory"}],
        "evidence": ["cmd:free -g"], "decided_by": "agent"});
    d.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    d.to_string()
}

#[test]
fn a_memory_is_recorded_reused_changed_and_remembers_how_it_went() {
    let h = Home::new("loop");
    let lab = project(&h);
    let home = h.0.join("data");
    let recall = |cwd: &Path, args: &[&str], input: &str| {
        let o = run_in(cwd, &home, args, input);
        (o.status.success(), text(&o))
    };
    assert!(recall(&lab, &["guide"], "").1.contains("homelab: no decisions yet"));
    assert!(!home.exists(), "asking for the guide must not create data");

    // Recorded, with the project taken from the folder and the file put into the repository.
    let first = waf("Run the homelab without a WAF", "Less than 2 GB of free RAM", &json!({"review_by": "2026-01-01"}));
    let (ok, out) = recall(&lab, &["decide"], &first);
    assert!(ok && out.contains("project homelab") && out.contains("docs"), "{out}");
    let old = out.split_whitespace().nth(1).unwrap().to_owned();

    // Reused: the agent learns that it must measure, and how, before it answers.
    assert!(recall(&lab, &["guide"], "").1.contains(&format!("overdue for review: 1\n    {old}")));
    let out = recall(&lab, &["ask", "WAF"], "").1;
    for part in ["OVERDUE since 2026-01-01", "measure", "Less than 2 GB of free RAM", "check: free -g", "Read it first"]
    {
        assert!(out.contains(part), "{part} missing in {out}");
    }

    // Changed: a silent second truth is not possible.
    let title = "Install a WAF in the homelab";
    let (ok, out) = recall(&lab, &["decide"], &waf(title, "At least 2 GB of free RAM", &json!({})));
    assert!(!ok && out.contains(&old) && out.contains("expired") && out.contains("was_wrong"), "{out}");
    let why = json!({"supersedes": old, "supersedes_reason": "expired"});
    let (ok, out) = recall(&lab, &["decide"], &waf(title, "At least 2 GB of free RAM", &why));
    assert!(ok, "{out}");
    let new = out.split_whitespace().nth(1).unwrap().to_owned();
    assert!(recall(&lab, &["used", &new, "failed", "It blocked the photo upload"], "").1.contains("also in"));

    // The third agent sees the whole story, also on a machine that only has the repository.
    for other_machine in [false, true] {
        let home = if other_machine { h.0.join("other") } else { home.clone() };
        if other_machine {
            run_in(&lab, &home, &["import", "docs/decisions", "--project", "homelab"], "");
        }
        let out = text(&run_in(&lab, &home, &["ask", "WAF"], ""));
        let (a, b) = (out.find(&format!("[{new}]")).unwrap(), out.find(&format!("[{old}]")).unwrap());
        assert!(a < b, "the active decision comes first: {out}");
        assert!(out.contains("FAILED on") && out.contains("It blocked the photo upload"), "{out}");
        assert!(out.contains(&format!("REPLACED by {new}: its conditions ended")), "{out}");
        let guide = text(&run_in(&lab, &home, &["guide"], ""));
        assert!(guide.contains("1 active decisions, 1 replaced") && guide.contains("failed before: 1"), "{guide}");
    }
}

#[test]
fn a_wrong_scope_is_not_mistaken_for_an_empty_memory() {
    let h = Home::new("scope");
    run_in(&project(&h), &h.0.join("data"), &["add", "The proxy listens on 8080"], "");
    let ask = |args: &[&str]| {
        let o = run_in(&std::env::temp_dir(), &h.0.join("data"), args, "");
        serde_json::from_slice::<Value>(&o.stdout).unwrap()
    };
    let v = ask(&["--json", "ask", "proxy", "--project", "homelba"]);
    assert_eq!(v["status"], "unknown_scope");
    assert!(v["next"][0].as_str().unwrap().contains("Known: homelab"));
    assert_eq!(ask(&["--json", "ask", "firewall", "--project", "homelab"])["status"], "none");
    assert_eq!(ask(&["--json", "ask", "proxy"])["knowledge"][0]["project"], "homelab");
    assert_eq!(ask(&["--json", "get", "nope"])["error"]["code"], "not_found");
    assert_eq!(ask(&["--json", "ask", "x", "--projct", "y"])["error"]["code"], "usage");
}

#[test]
fn an_answer_stays_short_but_never_loses_a_condition() {
    let h = Home::new("short");
    for i in 0..9 {
        let long = json!({"reason": "word ".repeat(900), "host": format!("h{i}")});
        let o = run_in(
            &std::env::temp_dir(),
            &h.0,
            &["decide"],
            &waf(&format!("Proxy rule {i}"), &format!("Case {i}"), &long),
        );
        assert!(o.status.success(), "{}", text(&o));
    }
    for args in [vec!["ask", "proxy", "rule", "-n", "9"], vec!["--json", "ask", "proxy", "rule", "-n", "9"]] {
        let out = text(&run_in(&std::env::temp_dir(), &h.0, &args, ""));
        assert!((0..9).all(|i| out.contains(&format!("Case {i}"))), "{out}");
        assert!(out.len() < 6000, "{} bytes", out.len());
    }
}

#[test]
fn a_repository_cannot_lead_a_write_out_of_itself() {
    let h = Home::new("escape");
    let lab = project(&h);
    for bad in ["../out", "/tmp/out", "docs/../../out"] {
        std::fs::write(lab.join(".recall.json"), json!({"decisions": bad}).to_string()).unwrap();
        let o = run_in(&lab, &h.0.join("data"), &["decide"], &waf("A", "B", &json!({})));
        assert!(!o.status.success() && text(&o).contains("inside the project"), "{bad}: {}", text(&o));
    }
}

#[test]
fn decisions_of_this_project_are_not_pushed_out_by_other_notes() {
    let h = Home::new("crowd");
    let (lab, home) = (project(&h), h.0.join("data"));
    let o = run_in(&lab, &home, &["decide"], &waf("Run the homelab without a WAF", "Little RAM", &json!({})));
    assert!(o.status.success(), "{}", text(&o));
    let notes: String = (0..40)
        .map(|i| format!("{}\n", json!({"title": format!("WAF web firewall reverse proxy {i}"), "body": "web firewall", "project": "wiki"})))
        .collect();
    assert!(run_in(&lab, &home, &["add", "--jsonl"], &notes).status.success());
    let ask = ["ask", "WAF", "web", "firewall", "reverse", "proxy"];
    let inside = text(&run_in(&lab, &home, &ask, ""));
    assert!(inside.contains("without a WAF") && inside.contains("KNOWLEDGE"), "{inside}");
    let outside = text(&run_in(&std::env::temp_dir(), &home, &ask, ""));
    assert!(!outside.contains("without a WAF"), "the crowd is too small to test anything: {outside}");
}
