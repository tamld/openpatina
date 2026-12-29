//! What each client has in its settings, and how to add to it. Used by `recall doctor`.
//! Settings are changed only by the client's own command, so its file format is its own business.

use std::path::{Path, PathBuf};

use openpatina::Result;
use serde_json::Value;

use crate::cli::Client;
use crate::probe::{self, Around};

/// How a client starts the memory.
pub struct Server {
    pub command: String,
    pub args: Vec<String>,
    pub memory: Option<String>,
    pub off: bool,
}

pub fn name(client: Client) -> &'static str {
    match client {
        Client::Claude => "claude",
        Client::Codex => "codex",
        Client::Opencode => "opencode",
    }
}

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn user() -> Result<PathBuf> {
    Ok(std::env::home_dir().filter(|h| !h.as_os_str().is_empty()).ok_or("no home folder found")?)
}

/// Folder with the settings of the user for this client.
pub fn folder(client: Client) -> Result<PathBuf> {
    Ok(match client {
        Client::Claude => var("CLAUDE_CONFIG_DIR").map_or_else(|| user().map(|u| u.join(".claude")), Ok)?,
        Client::Codex => var("CODEX_HOME").map_or_else(|| user().map(|u| u.join(".codex")), Ok)?,
        Client::Opencode => {
            var("XDG_CONFIG_HOME").map_or_else(|| user().map(|u| u.join(".config")), Ok)?.join("opencode")
        }
    })
}

/// Files that the client's own command changes.
pub fn settings(client: Client) -> Result<Vec<PathBuf>> {
    let folder = folder(client)?;
    Ok(match client {
        Client::Claude => vec![var("CLAUDE_CONFIG_DIR").map_or_else(user, Ok)?.join(".claude.json")],
        Client::Codex => vec![folder.join("config.toml")],
        Client::Opencode => vec![folder.join("opencode.json"), folder.join("opencode.jsonc")],
    })
}

/// The entry that counts in this folder. An error is not the same as no entry.
pub fn server(client: Client, program: &Path, here: &Path) -> Result<Option<Server>> {
    let ask = |args: &[&str]| -> Result<Value> {
        let out = probe::run(program, args, "", &Around::default())?;
        Ok(serde_json::from_str(&out).map_err(|e| format!("{} {}: {e}", name(client), args.join(" ")))?)
    };
    match client {
        Client::Claude => claude(here),
        Client::Codex => {
            let all = ask(&["mcp", "list", "--json"])?;
            let entry = all.as_array().ok_or("codex mcp list: not a list")?.iter().find(|s| s["name"] == "openpatina");
            Ok(entry.map(|s| {
                let start = &s["transport"];
                read(&start["command"], &start["args"], &start["env"], s["enabled"] == false)
            }))
        }
        Client::Opencode => {
            // `mcp list` shows nothing until the servers are connected; the settings are there at once.
            let all = ask(&["debug", "config", "--standalone"])?;
            let parts = all.as_array().ok_or("opencode debug config: not a list")?;
            let entry = parts.iter().rev().map(|p| &p["info"]["mcp"]["servers"]["openpatina"]).find(|s| s.is_object());
            Ok(entry.map(|s| {
                let words = s["command"].as_array().cloned().unwrap_or_default();
                let (first, rest) = words.split_first().map_or((Value::Null, vec![]), |(f, r)| (f.clone(), r.to_vec()));
                read(&first, &rest.into(), &s["environment"], s["disabled"] == true)
            }))
        }
    }
}

fn read(command: &Value, args: &Value, env: &Value, off: bool) -> Server {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    Server {
        command: text(command),
        args: args.as_array().map(|a| a.iter().map(text).collect()).unwrap_or_default(),
        memory: env["RECALL_HOME"].as_str().map(str::to_owned),
        off,
    }
}

/// Claude Code has no command that prints its settings as data. Order: this folder, the project, the user.
fn claude(here: &Path) -> Result<Option<Server>> {
    let load = |file: &Path| -> Result<Value> {
        if !file.exists() {
            return Ok(Value::Null);
        }
        let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        Ok(serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?)
    };
    let own = load(&settings(Client::Claude)?[0])?;
    let same = |a: &str, b: &Path| {
        let plain = |t: &str| t.trim_start_matches(r"\\?\").replace('\\', "/");
        let (a, b) = (plain(a), plain(&b.to_string_lossy()));
        if cfg!(windows) { a.eq_ignore_ascii_case(&b) } else { a == b }
    };
    let project = |folder: &Path| own["projects"].as_object()?.iter().find(|(k, _)| same(k, folder)).map(|(_, v)| v);
    let nearest = here.ancestors().find_map(project).unwrap_or(&Value::Null);
    let shared = here.ancestors().map(|f| f.join(".mcp.json")).find(|f| f.exists());
    let shared = shared.map_or(Ok(Value::Null), |f| load(&f))?;
    let entry = [nearest, &shared, &own].into_iter().map(|v| &v["mcpServers"]["openpatina"]).find(|s| s.is_object());
    let off = nearest["disabledMcpServers"].as_array().is_some_and(|l| l.iter().any(|n| n == "openpatina"));
    Ok(entry.map(|s| read(&s["command"], &s["args"], &s["env"], off)))
}

/// Variables that decide where the memory is and that the client does not pass on. Codex passes a fixed list
/// (`DEFAULT_ENV_VARS` in its source), so there the memory of the shell and the memory of the agent can differ.
pub fn hidden(client: Client) -> &'static [&'static str] {
    match client {
        Client::Codex => &["RECALL_HOME", "XDG_DATA_HOME"],
        Client::Claude | Client::Opencode => &[],
    }
}

/// The client's own command. It replaces an entry of the same name without a word, so call it only when there is none.
/// `memory` is written into the settings when it is not the usual folder: a client that was started from a window or
/// runs in the background does not have the variables of the shell.
pub fn add(client: Client, program: &Path, start: &str, memory: Option<&Path>) -> Result<()> {
    let memory = memory.map(|m| format!("RECALL_HOME={}", m.display()));
    let mut args = vec!["mcp", "add"];
    args.extend(match client {
        Client::Claude => &["--scope", "user"][..],
        Client::Codex => &[],
        Client::Opencode => &["--global"],
    });
    args.push("openpatina");
    args.extend(memory.iter().flat_map(|m| ["--env", m]));
    args.extend(["--", start, "mcp"]);
    probe::run(program, &args, "", &Around::default()).map(drop)
}
