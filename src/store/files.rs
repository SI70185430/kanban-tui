use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

use super::{Error, Result};

/// The lock file is permanent: unlinking it would allow two locked inodes.
/// Keep the descriptor alive until after SQLite closes. External replacement
/// of the directory, database or lock file is unsupported, not monitored.
pub(super) struct Lease {
    directory: PathBuf,
    pub(super) database: PathBuf,
    _lock: File,
}

impl Lease {
    pub(super) fn acquire(project: &Path, create: bool) -> Result<Self> {
        let project = project.canonicalize()?;
        if !project.is_dir() {
            return Err(Error::InvalidData("project is not a directory"));
        }
        let directory = project.join(".kanban-tui");
        if create {
            match fs::create_dir(&directory) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.into()),
            }
        }
        if !fs::symlink_metadata(&directory)?.is_dir() {
            return Err(Error::InvalidData("board directory is not a directory"));
        }
        let lock_path = directory.join("board.lock");
        let lock = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if !fs::symlink_metadata(&lock_path)?.is_file() {
                    return Err(Error::InvalidData("board lock is not a regular file"));
                }
                // Never create or truncate an existing lock path.
                OpenOptions::new().read(true).write(true).open(&lock_path)?
            }
            Err(e) => return Err(e.into()),
        };
        match lock.try_lock() {
            Ok(()) => (),
            Err(TryLockError::WouldBlock) => return Err(Error::Locked),
            Err(TryLockError::Error(e)) => return Err(e.into()),
        }
        Ok(Self {
            database: directory.join("board.sqlite3"),
            directory,
            _lock: lock,
        })
    }

    pub(super) fn sync_directory(&self) -> Result<()> {
        File::open(&self.directory)?.sync_all()?;
        Ok(())
    }
}
