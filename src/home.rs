//! Where the data lives when the user does not say so.

use std::path::PathBuf;

use crate::Result;

/// `$RECALL_HOME`, or a folder in the usual place for user data on each system.
/// It is outside Documents on purpose: macOS guards that folder and would ask for access.
pub fn default_dir() -> Result<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = var("RECALL_HOME") {
        return Ok(dir);
    }
    let base = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local").join("share")))
    };
    Ok(base.ok_or("no home folder found; set RECALL_HOME")?.join("agent-recall"))
}
