//! MCP server on standard input and output. Each agent session starts its own.

use std::io::{BufRead, Write};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::decision::{self, Decision};
use crate::engine::Engine;
use crate::record::Scope;
use crate::{Result, answer, facts};

const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

#[derive(Deserialize)]
struct Ask {
    words: String,
    #[serde(default = "five")]
    limit: usize,
    #[serde(flatten)]
    scope: Scope,
}

fn five() -> usize {
    5
}

pub fn serve(e: &mut Engine) -> Result<()> {
    let mut out = std::io::stdout().lock();
    let mut actor = String::from("mcp");
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(message) => handle(e, &message, &mut actor),
            Err(_) => Some(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "parse error"}})),
        };
        if let Some(reply) = reply {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

fn handle(e: &mut Engine, m: &Value, actor: &mut String) -> Option<Value> {
    let id = m.get("id")?; // without an id it is a notification: no reply
    let params = &m["params"];
    let result = match m["method"].as_str().unwrap_or_default() {
        "initialize" => {
            if let Some(name) = params["clientInfo"]["name"].as_str() {
                *actor = name.to_owned();
            }
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            json!({
                "protocolVersion": if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] },
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "agent-recall", "version": env!("CARGO_PKG_VERSION")},
                "instructions": include_str!("../assets/mcp-instructions.md"),
            })
        }
        "ping" => json!({}),
        "tools/list" => serde_json::from_str(include_str!("../assets/mcp-tools.json")).unwrap_or_default(),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let (text, failed) = match call(e, name, params["arguments"].clone(), actor) {
                Ok(text) => (text, false),
                Err(why) => (why.to_string(), true),
            };
            json!({"content": [{"type": "text", "text": text}], "isError": failed})
        }
        other => {
            let error = json!({"code": -32601, "message": format!("unknown method: {other}")});
            return Some(json!({"jsonrpc": "2.0", "id": id, "error": error}));
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn call(e: &mut Engine, name: &str, args: Value, actor: &str) -> Result<String> {
    let text = |key: &str| args[key].as_str().unwrap_or_default().to_owned();
    match name {
        "memory_ask" => {
            let q: Ask = serde_json::from_value(args)?;
            Ok(answer::text(&e.ask(&q.words, &q.scope, q.limit.min(50))?))
        }
        "memory_get" => {
            let id = text("id");
            let r = e.store.by_id(&id)?.ok_or_else(|| format!("no record: {id}; use memory_ask to find the id"))?;
            Ok(serde_json::to_string_pretty(&r)?)
        }
        "memory_trace" => Ok(answer::trace(&e.store.trace(&text("id"), args["back"] == true, 5)?)),
        "memory_add" => Ok(format!("stored {}", facts::add(e, serde_json::from_value(args)?)?)),
        "decision_record" => {
            let d: Decision = serde_json::from_value(args)?;
            Ok(format!("stored {}", decision::record(e, &d, None)?))
        }
        "decision_used" => {
            decision::used(e, &text("id"), &text("effect"), &text("note"), actor)?;
            Ok("noted".into())
        }
        other => Err(format!("unknown tool: {other}").into()),
    }
}
