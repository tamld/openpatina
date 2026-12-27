//! Finds out which project the caller is in, so that an agent does not have to guess a name.

use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::Result;
use crate::fault::fault;

pub const FILE: &str = ".recall.json";

/// Optional file in the top folder of a project.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Settings {
    project: String,
    /// Folder for decision files, relative to the project.
    decisions: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub root: PathBuf,
    pub decisions: Option<PathBuf>,
}

/// The project that `from` belongs to: the nearest folder with a settings file or a Git repository.
pub fn find(from: &Path) -> Result<Option<Project>> {
    let Some(root) = from.ancestors().find(|d| d.join(FILE).is_file() || d.join(".git").exists()) else {
        return Ok(None);
    };
    let file = root.join(FILE);
    let set: Settings = if file.is_file() {
        serde_json::from_str(&std::fs::read_to_string(&file)?)
            .map_err(|e| fault("settings", format!("{}: {e}", file.display())))?
    } else {
        Settings::default()
    };
    // The file comes with the repository, so it must not lead a write out of the repository.
    // Neither by its text nor through a link.
    let folder = root.join(&set.decisions);
    let real = folder.ancestors().find_map(|d| d.canonicalize().ok());
    let inside = Path::new(&set.decisions).components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        && real.is_some_and(|real| root.canonicalize().is_ok_and(|root| real.starts_with(root)));
    if !inside {
        return Err(fault("settings", format!("{}: decisions must be a folder inside the project", file.display())));
    }
    if set.project.contains(char::is_control) || set.project.chars().count() > 160 {
        return Err(fault("settings", format!("{}: project must be one short line", file.display())));
    }
    let name = if set.project.is_empty() { repository_name(root) } else { set.project };
    let decisions = (!set.decisions.is_empty()).then_some(folder);
    Ok(Some(Project { name, root: root.to_owned(), decisions }))
}

/// The folder name, but for a Git worktree the name of the main repository.
fn repository_name(root: &Path) -> String {
    let link = std::fs::read_to_string(root.join(".git")).unwrap_or_default();
    let main = link.strip_prefix("gitdir:").map(|p| PathBuf::from(p.trim())).and_then(|p| {
        let git = p.ancestors().find(|a| a.file_name().is_some_and(|n| n == ".git"))?.to_path_buf();
        git.parent().map(Path::to_path_buf)
    });
    main.as_deref().unwrap_or(root).file_name().unwrap_or_default().to_string_lossy().into_owned()
}
