//! The line that tells an agent to ask the memory: where each client reads it, and how it is added.

use std::io::Write;
use std::path::{Path, PathBuf};

use openpatina::Result;

use crate::cli::Client;
use crate::connect;

const LINE: &str = include_str!("../assets/reminder.md");

/// First file with the reminder among those that the client reads in this folder.
pub fn find(client: Client, here: &Path) -> Result<Option<PathBuf>> {
    let mut files = vec![global(client)?];
    let user = connect::user()?;
    let root = here.ancestors().find(|f| f.join(".git").exists()).unwrap_or(here);
    // Claude Code reads up to the top, codex up to the project, opencode up to the user's folder.
    let last = match client {
        Client::Claude => None,
        Client::Opencode if here.starts_with(&user) => Some(user.as_path()),
        _ => Some(root),
    };
    for folder in here.ancestors() {
        match client {
            Client::Claude => {
                files.extend(["CLAUDE.md", ".claude/CLAUDE.md", "CLAUDE.local.md"].map(|f| folder.join(f)));
            }
            Client::Codex => files.push(first(folder, "AGENTS.override.md", "AGENTS.md")),
            Client::Opencode => files.push(first(folder, "AGENTS.md", "CLAUDE.md")),
        }
        if Some(folder) == last {
            break;
        }
    }
    for file in files.into_iter().filter(|f| f.is_file()) {
        let text = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let text = String::from_utf8_lossy(&text);
        if text.lines().any(|l| l.contains("OpenPatina") && (l.contains("memory_ask") || l.contains("recall ask"))) {
            return Ok(Some(file));
        }
    }
    Ok(None)
}

/// These clients read one of two files in a folder, never both.
fn first(folder: &Path, wins: &str, else_this: &str) -> PathBuf {
    let file = folder.join(wins);
    if file.metadata().is_ok_and(|m| m.len() > 0) { file } else { folder.join(else_this) }
}

/// The file for all projects of the user.
fn global(client: Client) -> Result<PathBuf> {
    let folder = connect::folder(client)?;
    Ok(match client {
        Client::Claude => folder.join("CLAUDE.md"),
        Client::Codex => first(&folder, "AGENTS.override.md", "AGENTS.md"),
        Client::Opencode => {
            let (own, of_claude) = (folder.join("AGENTS.md"), connect::user()?.join(".claude").join("CLAUDE.md"));
            if !own.exists() && of_claude.exists() { of_claude } else { own }
        }
    })
}

/// Adds the reminder at the end of the global file. What stands there stays as it is.
pub fn add(client: Client) -> Result<PathBuf> {
    let file = global(client)?;
    if matches!(client, Client::Opencode) && !file.starts_with(connect::folder(client)?) {
        let why = "opencode reads it as long as it has no AGENTS.md of its own; a new one would hide it. Add the line \
                   there, or run `recall doctor --fix --client claude`";
        return Err(format!("{}: {why}", file.display()).into());
    }
    let before = if file.exists() { std::fs::read(&file)? } else { Vec::new() };
    if std::str::from_utf8(&before).is_err() {
        return Err(format!("{}: not UTF-8 text, nothing was added", file.display()).into());
    }
    backup(&file)?;
    std::fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?;
    let gap = if before.is_empty() || before.ends_with(b"\n") { "" } else { "\n" };
    let blank = if before.is_empty() { "" } else { "\n" };
    let mut text = format!("{gap}{blank}<!-- openpatina: start -->\n{}\n<!-- openpatina: end -->\n", LINE.trim_end());
    if before.windows(2).any(|w| w == b"\r\n") {
        text = text.replace('\n', "\r\n");
    }
    // Append, not write: whatever goes wrong, the old text is not touched.
    std::fs::OpenOptions::new().create(true).append(true).open(&file)?.write_all(text.as_bytes())?;
    Ok(file)
}

/// A copy next to the file. An older copy is kept.
pub fn backup(file: &Path) -> Result<()> {
    if !file.exists() {
        return Ok(());
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let mut copies = (1..).map(|n| file.with_file_name(format!("{name}.before-openpatina-{n}")));
    let free = copies.find(|c| !c.exists()).ok_or("no free name for a copy")?;
    std::fs::copy(file, &free).map_err(|e| format!("{}: {e}", free.display()))?;
    Ok(())
}
