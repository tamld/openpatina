//! Opening the memory where writing is not allowed, for example in the sandbox of an agent.

use std::fs::OpenOptions;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::sync::Arc;

use rusqlite::{Connection, OpenFlags};
use tantivy::directory::error::{DeleteError, LockError, OpenReadError, OpenWriteError};
use tantivy::directory::{
    Directory, DirectoryLock, FileHandle, Lock, MmapDirectory, WatchCallback, WatchHandle, WritePtr,
};

use crate::Result;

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
    let mut path = file.display().to_string().replace('\\', "/");
    for (from, to) in [("%", "%25"), ("?", "%3f"), ("#", "%23")] {
        path = path.replace(from, to);
    }
    let slash = if path.starts_with('/') { "" } else { "/" };
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
    Ok(Connection::open_with_flags(format!("file:{slash}{path}?{mode}"), flags)?)
}

/// The index folder without its lock files, which a reader could not create.
/// The lock only keeps old files from being deleted while they are opened.
/// If that happens here, opening fails and a second try finds the new files.
#[derive(Clone, Debug)]
pub struct ReadOnly(pub MmapDirectory);

impl Directory for ReadOnly {
    fn get_file_handle(&self, path: &Path) -> std::result::Result<Arc<dyn FileHandle>, OpenReadError> {
        self.0.get_file_handle(path)
    }
    fn exists(&self, path: &Path) -> std::result::Result<bool, OpenReadError> {
        self.0.exists(path)
    }
    fn atomic_read(&self, path: &Path) -> std::result::Result<Vec<u8>, OpenReadError> {
        self.0.atomic_read(path)
    }
    fn acquire_lock(&self, _: &Lock) -> std::result::Result<DirectoryLock, LockError> {
        Ok(DirectoryLock::from(Box::new(())))
    }
    fn watch(&self, callback: WatchCallback) -> tantivy::Result<WatchHandle> {
        self.0.watch(callback)
    }
    fn delete(&self, path: &Path) -> std::result::Result<(), DeleteError> {
        Err(DeleteError::IoError { io_error: Arc::new(refused()), filepath: path.into() })
    }
    fn open_write(&self, path: &Path) -> std::result::Result<WritePtr, OpenWriteError> {
        Err(OpenWriteError::IoError { io_error: Arc::new(refused()), filepath: path.into() })
    }
    fn atomic_write(&self, _: &Path, _: &[u8]) -> io::Result<()> {
        Err(refused())
    }
    fn sync_directory(&self) -> io::Result<()> {
        Ok(())
    }
}

fn refused() -> io::Error {
    io::Error::new(ErrorKind::PermissionDenied, HINT)
}
