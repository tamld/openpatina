//! The folder of the search index, for many processes on every system.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tantivy::directory::error::{DeleteError, LockError, OpenReadError, OpenWriteError};
use tantivy::directory::{
    Directory, DirectoryLock, FileHandle, Lock, MmapDirectory, WatchCallback, WatchHandle, WritePtr,
};
use tantivy::schema::Schema;
use tantivy::{Index, TantivyError};

use crate::Result;
use crate::read_only::HINT;

/// Windows refuses to replace a file while another process has it open, and to open it
/// while it is being replaced. Both last for moments only.
const PATIENCE: Duration = Duration::from_secs(5);

#[derive(Clone, Debug)]
pub struct Folder {
    inner: MmapDirectory,
    writable: bool,
}

impl Folder {
    /// Opens the index, and creates it if this process may do so.
    pub fn open_index(dir: &Path, schema: Schema, writable: bool) -> Result<Index> {
        if !writable {
            // Without locks a file can vanish while it is opened. A second try finds the new ones.
            let open = || Ok::<_, crate::Error>(Index::open(Self { inner: MmapDirectory::open(dir)?, writable })?);
            return open().or_else(|_| open());
        }
        std::fs::create_dir_all(dir)?;
        let folder = Self { inner: MmapDirectory::open(dir)?, writable };
        // Only one process may create the index. Otherwise a slow one could replace
        // the work of a fast one with an empty index.
        let _one = match Index::exists(&folder)? {
            true => None,
            false => Some(
                folder
                    .acquire_lock(&Lock { filepath: PathBuf::from(".create.lock"), is_blocking: true })
                    .map_err(|e| TantivyError::LockFailure(e, None))?,
            ),
        };
        Ok(Index::open_or_create(folder, schema)?)
    }
}

/// Tries again while Windows says that another process is using the file.
fn patient<T, E>(
    os_error: impl Fn(&E) -> Option<i32>,
    mut f: impl FnMut() -> std::result::Result<T, E>,
) -> std::result::Result<T, E> {
    let start = Instant::now();
    loop {
        match f() {
            Err(e) if cfg!(windows) && matches!(os_error(&e), Some(5 | 32)) && start.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(2));
            }
            other => return other,
        }
    }
}

fn read_error(e: &OpenReadError) -> Option<i32> {
    match e {
        OpenReadError::IoError { io_error, .. } => io_error.raw_os_error(),
        _ => None,
    }
}

impl Directory for Folder {
    fn get_file_handle(&self, path: &Path) -> std::result::Result<Arc<dyn FileHandle>, OpenReadError> {
        patient(read_error, || self.inner.get_file_handle(path))
    }
    fn exists(&self, path: &Path) -> std::result::Result<bool, OpenReadError> {
        self.inner.exists(path)
    }
    fn atomic_read(&self, path: &Path) -> std::result::Result<Vec<u8>, OpenReadError> {
        patient(read_error, || self.inner.atomic_read(path))
    }
    fn acquire_lock(&self, lock: &Lock) -> std::result::Result<DirectoryLock, LockError> {
        // A reader without write access cannot create lock files, and has nothing to protect.
        if self.writable { self.inner.acquire_lock(lock) } else { Ok(DirectoryLock::from(Box::new(()))) }
    }
    fn watch(&self, callback: WatchCallback) -> tantivy::Result<WatchHandle> {
        self.inner.watch(callback)
    }
    fn delete(&self, path: &Path) -> std::result::Result<(), DeleteError> {
        if self.writable {
            return self.inner.delete(path);
        }
        Err(DeleteError::IoError { io_error: Arc::new(refused()), filepath: path.into() })
    }
    fn open_write(&self, path: &Path) -> std::result::Result<WritePtr, OpenWriteError> {
        if self.writable {
            return self.inner.open_write(path);
        }
        Err(OpenWriteError::IoError { io_error: Arc::new(refused()), filepath: path.into() })
    }
    fn atomic_write(&self, path: &Path, data: &[u8]) -> io::Result<()> {
        if !self.writable {
            return Err(refused());
        }
        patient(io::Error::raw_os_error, || self.inner.atomic_write(path, data))
    }
    fn sync_directory(&self) -> io::Result<()> {
        if self.writable { self.inner.sync_directory() } else { Ok(()) }
    }
}

fn refused() -> io::Error {
    io::Error::new(ErrorKind::PermissionDenied, HINT)
}
