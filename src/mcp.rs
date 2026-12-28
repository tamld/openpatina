//! MCP server on standard input and output. Each agent session starts its own.

use std::io::{BufRead, Write};
use std::path::Path;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::decision::Decision;
use crate::engine::Engine;
use crate::fault::not_found;
use crate::project::Project;
use crate::record::{Record, Scope};
use crate::{Result, answer, brief, decide, facts, shell, uses, view};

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

struct Session<'a> {
    e: &'a mut Engine,
    dir: &'a Path,
    here: Option<&'a Project>,
    actor: String,
}

pub fn serve(e: &mut Engine, dir: &Path, here: Option<&Project>) -> Result<()> {
    let mut out = std::io::stdout().lock();
    let mut session = Session { e, dir, here, actor: "mcp".into() };
    // Bytes, not text: one bad line gets an error, it must not end the session.
    for line in std::io::stdin().lock().split(b'\n') {
        let line = line?;
        if line.trim_ascii().is_empty() {
            continue;
        }
        let reply = match serde_json::from_slice::<Value>(&line) {
            Ok(message) => handle(&mut session, &message),
            Err(_) => Some(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "parse error"}})),
        };
        if let Some(reply) = reply {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

fn handle(s: &mut Session, m: &Value) -> Option<Value> {
    let id = m.get("id")?; // without an id it is a notification: no reply
    let params = &m["params"];
    let result = match m["method"].as_str().unwrap_or_default() {
        "initialize" => {
            if let Some(name) = params["clientInfo"]["name"].as_str() {
                s.actor = name.to_owned();
            }
            // The agent must not take a broken memory for an empty one.
            let brief = brief::at(s.dir, s.here)
                .unwrap_or_else(|e| format!("THE MEMORY CANNOT BE READ. Tell your user: {e}\n"));
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            json!({
                "protocolVersion": if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] },
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "openpatina", "version": env!("CARGO_PKG_VERSION")},
                "instructions": format!("{}\n{brief}", include_str!("../assets/mcp-instructions.md")),
            })
        }
        "ping" => json!({}),
        "tools/list" => serde_json::from_str(include_str!("../assets/mcp-tools.json")).unwrap_or_default(),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let (text, failed) = match call(s, name, params["arguments"].clone()) {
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

fn call(s: &mut Session, name: &str, args: Value) -> Result<String> {
    let e = &mut *s.e;
    let text = |key: &str| args[key].as_str().unwrap_or_default().to_owned();
    match name {
        "memory_ask" => {
            let q: Ask = serde_json::from_value(args)?;
            let found = e.ask_from(s.here.map_or("", |p| &p.name), &q.words, &q.scope, q.limit.min(50))?;
            Ok(answer::text(&view::view(e, found, &q.scope)?))
        }
        "memory_get" => {
            let id = text("id");
            let r = e.store.by_id(&id)?.ok_or_else(|| not_found(&id))?;
            Ok(serde_json::to_string_pretty(&r)?)
        }
        "memory_trace" => Ok(answer::trace(&e.store.trace(&text("id"), args["back"] == true, 5)?)),
        "memory_add" => {
            let mut r: Record = serde_json::from_value(args)?;
            if r.project.is_empty() {
                r.project = s.here.map(|p| p.name.clone()).unwrap_or_default();
            }
            Ok(facts::stored(&facts::add(e, r)?))
        }
        "decision_record" => {
            let d: Decision = serde_json::from_value(args)?;
            Ok(facts::stored(&decide::record_here(e, d, None, s.here)?))
        }
        "decision_used" => {
            let file = uses::used(e, &text("id"), &text("effect"), &text("note"), &s.actor)?;
            Ok(file.map_or("noted".into(), |f| format!("noted, also in {}", shell::path(&f))))
        }
        other => Err(format!("unknown tool: {other}").into()),
    }
}
