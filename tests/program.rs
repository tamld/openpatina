//! The real program, as an agent meets it.

mod common;

use common::{Home, run, text};
use serde_json::{Value, json};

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
fn every_mcp_field_is_described() {
    fn check(path: &str, schema: &Value) {
        for (name, field) in schema["properties"].as_object().into_iter().flatten() {
            let path = format!("{path}.{name}");
            assert!(field["description"].is_string(), "{path}");
            check(&path, &field["items"]);
        }
    }
    let h = Home::new("schema");
    let out = run(&h.0, &["mcp"], &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string());
    let reply: Value = serde_json::from_slice(&out.stdout).unwrap();
    for tool in reply["result"]["tools"].as_array().unwrap() {
        assert!(tool["description"].is_string());
        check(tool["name"].as_str().unwrap(), &tool["inputSchema"]);
    }
}
