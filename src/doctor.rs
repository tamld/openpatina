//! `recall doctor`: can the agents on this machine reach the memory, and are they told to? `--fix` adds what is missing.

use std::path::{Path, PathBuf};

use openpatina::{Result, home, shell};
use serde_json::json;

use crate::cli::Client;
use crate::{connect, probe, reminder};

struct Check {
    what: &'static str,
    ok: bool,
    added: bool,
    text: String,
}

/// Prints the report. True when nothing is wrong.
pub fn run(only: &[Client], fix: bool, as_json: bool, home: Option<&Path>) -> Result<bool> {
    let here = std::env::current_dir()?;
    let memory = std::path::absolute(home.map_or_else(home::default_dir, |h| Ok(h.to_owned()))?)?;
    let all = [Client::Claude, Client::Codex, Client::Opencode];
    let mut report = Vec::new();
    for client in if only.is_empty() { &all[..] } else { only } {
        let checks = probe::find(connect::name(*client)).map(|program| {
            [server(*client, &program, &here, &memory, fix), line(*client, &here, fix)]
                .map(|r| r.unwrap_or_else(|(what, e)| bad(what, e.to_string())))
        });
        report.push((connect::name(*client), checks));
    }
    let found = report.iter().filter(|(_, c)| c.is_some()).count();
    let mut wrong: Vec<&str> = Vec::new();
    if found == 0 || (!only.is_empty() && found < only.len()) {
        wrong.push("no program of this name on PATH, so there is nothing to connect");
    }
    let ok = wrong.is_empty() && report.iter().flat_map(|(_, c)| c).flatten().all(|c| c.ok);
    if as_json {
        let clients = report.iter().map(|(name, checks)| {
            let checks = checks.iter().flatten();
            let checks: Vec<_> =
                checks.map(|c| json!({"check": c.what, "ok": c.ok, "added": c.added, "text": c.text})).collect();
            json!({"client": name, "installed": !checks.is_empty(), "checks": checks})
        });
        println!("{}", json!({"ok": ok, "clients": clients.collect::<Vec<_>>(), "problems": wrong}));
        return Ok(ok);
    }
    for (name, checks) in &report {
        let Some(checks) = checks else {
            println!("{name}: not installed, left out");
            continue;
        };
        println!("{name}");
        for c in checks {
            let mark = if c.added {
                "added"
            } else if c.ok {
                "ok"
            } else {
                "WRONG"
            };
            println!("  {mark:<6} {}: {}", c.what, c.text);
        }
    }
    wrong.iter().for_each(|w| println!("WRONG  {w}"));
    println!(
        "{}",
        if ok {
            "The agents can ask the memory. Whether they do is up to them; `recall status` counts the uses they report."
        } else {
            "Not everything is right, see WRONG."
        }
    );
    Ok(ok)
}

type Checked = std::result::Result<Check, (&'static str, openpatina::Error)>;

fn bad(what: &'static str, text: String) -> Check {
    Check { what, ok: false, added: false, text }
}

const ADD: &str = "`recall doctor --fix` adds it";

fn server(client: Client, program: &Path, here: &Path, wanted: &Path, fix: bool) -> Checked {
    const WHAT: &str = "MCP server";
    let failed = |e| (WHAT, e);
    let mut entry = connect::server(client, program, here).map_err(failed)?;
    let mut added = false;
    if entry.is_none() && fix {
        for file in connect::settings(client).map_err(failed)? {
            reminder::backup(&file).map_err(failed)?;
        }
        let unusual = (wanted != usual().map_err(failed)?).then_some(wanted);
        connect::add(client, program, &start().map_err(failed)?, unusual).map_err(failed)?;
        entry = connect::server(client, program, here).map_err(failed)?;
        if entry.is_none() {
            return Ok(bad(
                WHAT,
                format!("{} said that it added the server, but it is not there", connect::name(client)),
            ));
        }
        added = true;
    }
    let Some(entry) = entry else { return Ok(bad(WHAT, format!("not in the settings; {ADD}"))) };
    let memory = answers(client, &entry).map_err(failed)?;
    let same = |a: &Path, b: &Path| a == b || a.canonicalize().ok().is_some_and(|a| Some(a) == b.canonicalize().ok());
    if !same(Path::new(&memory.folder), wanted) {
        let text = "uses another memory than this shell: {}, here it is {}. Give the entry the variable RECALL_HOME";
        let text = text.replacen("{}", &memory.folder, 1).replacen("{}", &wanted.display().to_string(), 1);
        return Ok(bad(WHAT, text));
    }
    let text = format!("`{} mcp` starts and answers, {} records in {}", entry.command, memory.records, memory.folder);
    Ok(Check { what: WHAT, ok: true, added, text })
}

/// Where the memory is when no variable says so.
fn usual() -> Result<PathBuf> {
    let user = connect::user()?;
    let base = if cfg!(windows) { std::env::var_os("LOCALAPPDATA").map(PathBuf::from) } else { None };
    Ok(base.unwrap_or_else(|| user.join(".local").join("share")).join("openpatina"))
}

/// Starts the entry only when it is this program: settings can come from a strange repository.
fn answers(client: Client, entry: &connect::Server) -> Result<probe::Memory> {
    let name = connect::name(client);
    let again = match client {
        Client::Opencode => "take the entry `openpatina` out of opencode.json".into(),
        _ => format!("run `{name} mcp remove openpatina`"),
    };
    let again = format!("If you do not want that, {again}, then run `recall doctor --fix`");
    if entry.off {
        return Err(format!("switched off in the settings of {name}; it stays off until you switch it on").into());
    }
    let found = probe::find(&entry.command)
        .ok_or_else(|| format!("the settings start `{}`, and there is no such program. {again}", entry.command))?;
    if found.canonicalize()? != std::env::current_exe()?.canonicalize()? {
        return Err(format!("the settings start another program: {}. {again}", found.display()).into());
    }
    let args: Vec<&str> = entry.args.iter().map(String::as_str).collect();
    let before = match args[..] {
        ["mcp"] => &[][..],
        ["--home", _, "mcp"] => &args[..2],
        _ => return Err(format!("the settings start it with other words: {}. {again}", args.join(" ")).into()),
    };
    let around = probe::Around { memory: entry.memory.as_deref(), hidden: connect::hidden(client) };
    probe::memory(&found, before, &around)
}

/// What a client should start. On Windows every program knows the user's PATH, so the name is enough and survives a
/// move. Elsewhere a program that was started from a window does not, so it needs the path; the one on PATH if it is
/// this program, because a package manager puts a link there that stays when the version changes.
fn start() -> Result<String> {
    let exe = std::env::current_exe()?;
    let name = exe.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let on_path = probe::find(&name).filter(|f| f.canonicalize().ok() == exe.canonicalize().ok());
    Ok(match on_path {
        Some(_) if cfg!(windows) => name,
        found => shell::path(&found.unwrap_or(exe).display().to_string()).to_owned(),
    })
}

fn line(client: Client, here: &Path, fix: bool) -> Checked {
    const WHAT: &str = "reminder";
    let failed = |e| (WHAT, e);
    let mut found = reminder::find(client, here).map_err(failed)?;
    let mut added = false;
    if found.is_none() && fix {
        reminder::add(client).map_err(failed)?;
        found = reminder::find(client, here).map_err(failed)?;
        added = true;
    }
    Ok(match found {
        Some(file) => Check { what: WHAT, ok: true, added, text: shell::path(&file.display().to_string()).into() },
        None => bad(WHAT, format!("no file that {} reads here tells it to ask; {ADD}", connect::name(client))),
    })
}
