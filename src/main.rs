mod args;
mod cli;

use std::io::Read;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use agent_recall::engine::Engine;
use agent_recall::record::Record;
use agent_recall::{Result, answer, decision, facts, home, import, index, mcp};
use clap::Parser;
use cli::{Cli, Client, Command};
use serde_json::json;

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("recall: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    // These need no data folder.
    match &cli.command {
        Command::Guide => return show(include_str!("../assets/guide.md")),
        Command::Decide { example: true, .. } => return show(include_str!("../assets/decision-example.json")),
        Command::Skill { install } => return skill(install.as_deref()),
        Command::Mcp { config: Some(client) } => return show(&config(*client)?),
        _ => {}
    }
    let dir = cli.home.map_or_else(home::default_dir, Ok)?;
    if matches!(cli.command, Command::Reindex) && dir.join(index::FOLDER).exists() {
        std::fs::remove_dir_all(dir.join(index::FOLDER))?;
    }
    let mut e = Engine::open(&dir)?;
    let say = |text: String, value: serde_json::Value| {
        if cli.json { println!("{value}") } else { println!("{}", text.trim_end()) }
    };
    match cli.command {
        Command::Ask { words, scope, limit } => {
            let found = e.ask(&words.join(" "), &scope.into(), limit)?;
            say(answer::text(&found), answer::json(&found));
        }
        Command::Get { id } => {
            let r = e.store.by_id(&id)?.ok_or_else(|| format!("no record: {id}; use `recall ask` to find the id"))?;
            println!("{}", serde_json::to_string_pretty(&r)?);
        }
        Command::Trace { id, back, depth } => {
            let steps = e.store.trace(&id, back, depth)?;
            say(answer::trace(&steps), json!(steps));
        }
        Command::Decide { file, to, .. } => {
            let text = if file == "-" {
                stdin()?
            } else {
                std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?
            };
            let d =
                serde_json::from_str(&text).map_err(|e| format!("{e}; `recall decide --example` prints the format"))?;
            let id = decision::record(&mut e, &d, to.as_deref())?;
            say(format!("stored {id}"), json!({"id": id}));
        }
        Command::Used { id, effect, note, actor } => {
            decision::used(&e, &id, &effect, &note, &actor)?;
            say("noted".into(), json!({"id": id, "effect": effect}));
        }
        Command::Add { jsonl: true, .. } => {
            let mut records = Vec::new();
            for (n, line) in stdin()?.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
                let mut r: Record =
                    serde_json::from_str(line).map_err(|e| format!("line {}: {e}; nothing stored", n + 1))?;
                facts::prepare(&mut r).map_err(|e| format!("line {}: {e}; nothing stored", n + 1))?;
                records.push(r);
            }
            e.put(&records)?;
            say(format!("stored {}", records.len()), json!({"stored": records.len()}));
        }
        Command::Add { title, fact, .. } => {
            let id = facts::add(&mut e, fact.record(title.unwrap_or_default()))?;
            say(format!("stored {id}"), json!({"id": id}));
        }
        Command::Rm { id } => {
            if !e.store.delete(&id)? {
                return Err(format!("no record: {id}").into());
            }
            say(format!("deleted {id}"), json!({"deleted": id}));
        }
        Command::Import { folder, project } => {
            let folder = folder.canonicalize().map_err(|e| format!("{}: {e}", folder.display()))?;
            let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let r = import::import(&mut e, &folder, &project.unwrap_or(name))?;
            for f in &r.bad_header {
                eprintln!("header is not valid YAML, imported as plain text: {f}");
            }
            say(
                format!("changed {}  unchanged {}  removed {}", r.changed, r.unchanged, r.removed),
                json!({"changed": r.changed, "unchanged": r.unchanged, "removed": r.removed, "bad_header": r.bad_header}),
            );
        }
        Command::Status | Command::Reindex => {
            let behind = e.refresh(Duration::from_secs(600))?;
            let (records, uses) = (e.store.count()?, e.store.use_count()?);
            say(
                format!("records {records}\nnot indexed {behind}\nreported uses {uses}\nfolder {}", dir.display()),
                json!({"records": records, "not_indexed": behind, "uses": uses, "folder": dir}),
            );
        }
        Command::Mcp { .. } => mcp::serve(&mut e)?,
        Command::Guide | Command::Skill { .. } => {}
    }
    Ok(())
}

fn show(text: &str) -> Result<()> {
    println!("{}", text.trim_end());
    Ok(())
}

fn stdin() -> Result<String> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text)?;
    Ok(text)
}

fn skill(install: Option<&Path>) -> Result<()> {
    let text = include_str!("../assets/skill/SKILL.md");
    let Some(folder) = install else { return show(text) };
    let folder = folder.join("agent-recall");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("SKILL.md"), text)?;
    show(&format!("installed {}", folder.join("SKILL.md").display()))
}

fn config(client: Client) -> Result<String> {
    let exe = std::env::current_exe()?.display().to_string();
    Ok(match client {
        Client::Claude => format!("claude mcp add --scope user agent-recall -- {exe:?} mcp"),
        Client::Codex => {
            format!("# ~/.codex/config.toml\n[mcp_servers.agent-recall]\ncommand = {exe:?}\nargs = [\"mcp\"]")
        }
        Client::Opencode => {
            let entry = json!({"mcp": {"agent-recall": {"type": "local", "command": [exe, "mcp"], "enabled": true}}});
            serde_json::to_string_pretty(&entry)?
        }
    })
}
