//! Opening the memory where writing is not allowed, for example in the sandbox of an agent.

use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::path::Path;

use crate::Result;
use rusqlite::{Connection, OpenFlags};

pub const HINT: &str = "the data folder is not writable here, only searching and reading work. \
Use the MCP tools (`recall mcp --config`), or allow this program to write to the folder that `recall status` shows";

/// False when the store exists but this process may not change it.
pub fn is_writable(file: &Path) -> bool {
    match OpenOptions::new().write(true).open(file) {
        Err(e) => !matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem),
        Ok(_) => true,
    }
}

pub fn sqlite(file: &Path) -> Result<Connection> {
    let mut wal = file.as_os_str().to_owned();
    wal.push("-wal");
    // SQLite needs its shared files to read a store in use. Without them nobody has the store
    // open, everything is in the main file, and it is safe to read that file alone.
    let mode = if Path::new(&wal).exists() { "mode=ro" } else { "immutable=1" };
    let mut path = std::path::absolute(file)?.display().to_string().replace('\\', "/");
    for (from, to) in [("%", "%25"), ("?", "%3f"), ("#", "%23")] {
        path = path.replace(from, to);
    }
    let slash = if path.starts_with('/') { "" } else { "/" };
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
    Ok(Connection::open_with_flags(format!("file:{slash}{path}?{mode}"), flags)?)
}
