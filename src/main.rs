mod args;
mod cli;
mod clients;
mod connect;
mod doctor;
mod probe;
mod reminder;

use std::collections::BTreeMap;
use std::io::Read;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use cli::{Cli, Command};
use openpatina::engine::Engine;
use openpatina::fault::{self, not_found};
use openpatina::record::Record;
use openpatina::{Result, answer, brief, decide, facts, home, hook, import, index, mcp, project, shell, uses, view};
use serde_json::json;

fn main() -> ExitCode {
    let json = std::env::args_os().any(|a| a == "--json");
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) if json && e.use_stderr() => {
            println!("{}", fault::json(&fault::fault("usage", e.to_string())));
            return ExitCode::from(2);
        }
        Err(e) => e.exit(),
    };
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // With --json the standard output is always JSON, also for errors.
            if json {
                println!("{}", fault::json(&e))
            } else {
                eprintln!("recall: {e}")
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    // These need no data folder.
    match &cli.command {
        Command::Decide { example: true, .. } => return show(include_str!("../assets/decision-example.json")),
        Command::Skill { install } => return show(&clients::skill(install.as_deref())?),
        Command::Mcp { config: Some(client) } => return show(&clients::config(*client)?),
        Command::Hook { config: Some(client) } => return show(&clients::hook(*client)?),
        Command::Doctor { fix, client } => {
            // The report is on standard output already; only the exit code is left to say.
            if !doctor::run(client, *fix, cli.json, cli.home.as_deref())? {
                std::process::exit(1);
            }
            return Ok(());
        }
        _ => {}
    }
    let dir = cli.home.map_or_else(home::default_dir, Ok)?;
    if matches!(cli.command, Command::Hook { .. }) {
        // A memory in trouble must never stand between the user and the agent.
        match stdin().and_then(|input| hook::reply(&dir, &input)) {
            Ok(reply) => print!("{}", reply.unwrap_or_default()),
            // Standard error of a hook that succeeds is not shown, and a broken memory must not look like an empty one.
            Err(e) => {
                eprintln!("recall hook: {e}");
                let text = format!("OpenPatina is in trouble, no decision was looked up for this request: {e}");
                print!("{}", serde_json::json!({"systemMessage": text}));
            }
        }
        return Ok(());
    }
    let here = project::find(&std::env::current_dir()?)?;
    if matches!(cli.command, Command::Guide) {
        return show(&format!("{}\n{}", include_str!("../assets/guide.md"), brief::at(&dir, here.as_ref())?));
    }
    if matches!(cli.command, Command::Reindex) && dir.join(index::FOLDER).exists() {
        std::fs::remove_dir_all(dir.join(index::FOLDER))?;
    }
    let mut e = Engine::open(&dir)?;
    let say = |text: String, value: serde_json::Value| {
        if cli.json { println!("{value}") } else { println!("{}", text.trim_end()) }
    };
    match cli.command {
        Command::Ask { words, scope, limit } => {
            let scope = scope.into();
            let home = here.map(|p| p.name).unwrap_or_default();
            let found = view::view(&e, e.ask_from(&home, &words.join(" "), &scope, limit)?, &scope)?;
            say(answer::text(&found), json!(found));
        }
        Command::Get { id } => {
            let r = e.store.by_id(&id)?.ok_or_else(|| not_found(&id))?;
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
            let r = decide::record_here(&mut e, d, to.as_deref(), here.as_ref())?;
            say(facts::stored(&r), json!({"id": r.id, "project": r.project, "file": shell::path(&r.source)}));
        }
        Command::Used { id, effect, note, actor } => {
            let file = uses::used(&e, &id, &effect, &note, &actor)?;
            let file = file.as_deref().map(shell::path);
            let also = file.map(|f| format!(", also in {f}")).unwrap_or_default();
            say(format!("noted{also}"), json!({"id": id, "effect": effect, "file": file}));
        }
        Command::Add { jsonl: true, .. } => {
            let text = stdin()?;
            let _lock = e.exclusive()?;
            let mut records = Vec::new();
            for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
                let mut r: Record =
                    serde_json::from_str(line).map_err(|e| format!("line {}: {e}; nothing stored", n + 1))?;
                let named = !r.id.is_empty();
                facts::prepare(&mut r)
                    .and_then(|()| facts::free(&e, &r, named))
                    .map_err(|e| format!("line {}: {e}; nothing stored", n + 1))?;
                records.push(r);
            }
            e.put(&records)?;
            say(format!("stored {}", records.len()), json!({"stored": records.len()}));
        }
        Command::Add { title, fact, .. } => {
            let mut fact = fact.record(title.unwrap_or_default());
            if fact.project.is_empty() {
                fact.project = here.map(|p| p.name).unwrap_or_default();
            }
            let r = facts::add(&mut e, fact)?;
            say(facts::stored(&r), json!({"id": r.id, "project": r.project}));
        }
        Command::Rm { id } => {
            if !e.store.delete(&id)? {
                return Err(not_found(&id));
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
            for id in &r.kept {
                eprintln!("not imported, this id is already stored from another place: {id}");
            }
            say(
                format!("changed {}  unchanged {}  removed {}", r.changed, r.unchanged, r.removed),
                json!({"changed": r.changed, "unchanged": r.unchanged, "removed": r.removed,
                    "bad_header": r.bad_header, "not_imported": r.kept}),
            );
        }
        Command::Status | Command::Reindex => {
            let behind = e.refresh(Duration::from_secs(600))?;
            let (records, counts) = (e.store.count()?, e.store.use_counts()?);
            let total: i64 = counts.iter().map(|c| c.1).sum();
            let each = counts.iter().map(|(effect, n)| format!("\n  {effect} {n}")).collect::<String>();
            say(
                format!(
                    "records {records}\nnot indexed {behind}\nreported uses {total}{each}\nfolder {}",
                    dir.display()
                ),
                json!({"records": records, "not_indexed": behind, "uses": counts.into_iter().collect::<BTreeMap<_, _>>(), "folder": dir}),
            );
        }
        Command::Mcp { .. } => mcp::serve(&mut e, &dir, here.as_ref())?,
        Command::Guide | Command::Skill { .. } | Command::Hook { .. } | Command::Doctor { .. } => {}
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
