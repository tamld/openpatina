//! Connecting other programs. Everything here prints; only `skill --install` writes, and only its own file.

use std::path::Path;

use openpatina::Result;
use serde_json::json;

use crate::cli::{Client, HookClient};

pub fn skill(install: Option<&Path>) -> Result<String> {
    let text = include_str!("../assets/skill/SKILL.md");
    let Some(folder) = install else { return Ok(text.into()) };
    let folder = folder.join("openpatina");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("SKILL.md"), text)?;
    Ok(format!("installed {}", folder.join("SKILL.md").display()))
}

pub fn config(client: Client) -> Result<String> {
    let exe = std::env::current_exe()?.display().to_string();
    let server = match client {
        Client::Claude => format!("claude mcp add --scope user openpatina -- {} mcp", quoted(&exe)),
        Client::Codex => {
            format!("# ~/.codex/config.toml\n[mcp_servers.openpatina]\ncommand = {}\nargs = [\"mcp\"]", json!(exe))
        }
        Client::Opencode => {
            let entry = json!({"mcp": {"servers": {"openpatina": {"type": "local", "command": [exe, "mcp"]}}}});
            format!("# ~/.config/opencode/opencode.json\n{}", serde_json::to_string_pretty(&entry)?)
        }
    };
    // Measured: with the server alone an agent asked in 1 of 4 cases, with this line in 8 of 8.
    let line = include_str!("../assets/reminder.md").trim_end();
    Ok(format!("{server}\n\n# Add this line to the instruction file of the agent (AGENTS.md or CLAUDE.md):\n{line}"))
}

/// The path as one word for a shell, whatever characters the user has in the name of a folder.
fn quoted(path: &str) -> String {
    if cfg!(windows) { format!("\"{path}\"") } else { format!("'{}'", path.replace('\'', r"'\''")) }
}

/// Both clients use the same form.
pub fn hook(client: HookClient) -> Result<String> {
    let exe = std::env::current_exe()?.display().to_string();
    let entry = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": format!("{} hook", quoted(&exe)), "timeout": 5}]}]}});
    let file = match client {
        HookClient::Claude => "~/.claude/settings.json",
        HookClient::Codex => "~/.codex/hooks.json",
    };
    Ok(format!("# {file}, next to the entries that are there\n{}", serde_json::to_string_pretty(&entry)?))
}
