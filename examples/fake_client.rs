//! Stands in for claude, codex and opencode in `tests/doctor.rs`, which copies it under these names.
//! Like the real ones, `mcp add` replaces an entry of the same name without a word.
//! `FAKE=fails` makes `mcp add` fail, `FAKE=forgets` lets it end well without doing anything.

use std::path::PathBuf;

use serde_json::{Value, json};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let me = PathBuf::from(&args[0]).file_stem().unwrap().to_string_lossy().into_owned();
    let folder = |name: &str| PathBuf::from(std::env::var_os(name).unwrap());
    let file = match me.as_str() {
        "claude" => folder("CLAUDE_CONFIG_DIR").join(".claude.json"),
        "codex" => folder("CODEX_HOME").join("config.toml"),
        _ => folder("XDG_CONFIG_HOME").join("opencode/opencode.json"),
    };
    let mut all: Value =
        std::fs::read_to_string(&file).map_or(json!({}), |t| serde_json::from_str(&t).expect("broken settings"));
    let mut words: Vec<&str> = args[1..].iter().map(String::as_str).collect();
    let mut env = json!({});
    if let Some(at) = words.iter().position(|w| *w == "--env") {
        let (name, value) = words[at + 1].split_once('=').unwrap();
        env[name] = value.into();
        words.drain(at..at + 2);
    }
    match (me.as_str(), &words[..]) {
        ("codex", ["mcp", "list", "--json"]) => {
            let own = all["servers"].as_object().cloned().unwrap_or_default();
            println!("{}", own.into_iter().map(|(_, v)| v).collect::<Value>());
        }
        ("opencode", ["debug", "config", "--standalone"]) => {
            println!("{}", json!([{"type": "document", "info": all}, {"type": "directory"}]));
        }
        ("claude", ["mcp", "add", "--scope", "user", name, "--", command, rest @ ..]) => {
            all["mcpServers"][name] = json!({"type": "stdio", "command": command, "args": rest, "env": env});
        }
        ("codex", ["mcp", "add", name, "--", command, rest @ ..]) => {
            all["servers"][name] = json!({"name": name, "enabled": true,
                "transport": {"type": "stdio", "command": command, "args": rest, "env": env}});
        }
        ("opencode", ["mcp", "add", "--global", name, "--", command, rest @ ..]) => {
            let command: Vec<_> = [command].into_iter().chain(rest).collect();
            all["mcp"]["servers"][name] = json!({"type": "local", "command": command, "environment": env});
        }
        _ => panic!("{me} does not know {words:?}"),
    }
    if words[1] == "add" {
        match std::env::var("FAKE").as_deref() {
            Ok("fails") => {
                eprintln!("settings are locked");
                std::process::exit(3);
            }
            Ok("forgets") => {}
            _ => std::fs::write(file, all.to_string()).unwrap(),
        }
    }
}
