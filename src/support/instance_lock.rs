//! One server per database (001 FR-019): an exclusive lock on the configured lock file, held for
//! the life of the process. The operating system drops it when the process ends, even on a crash.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("another wattlark server holds {0}; only one server may poll the meters")]
    Held(String),
    #[error("cannot open lock file {0}: {1}")]
    Open(String, std::io::Error),
}

#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    pub fn acquire(path: &Path) -> Result<Self, LockError> {
        let shown = path.display().to_string();
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| LockError::Open(shown.clone(), e))?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .map_err(|e| LockError::Open(shown.clone(), e))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(LockError::Held(shown)),
            Err(TryLockError::Error(e)) => Err(LockError::Open(shown, e)),
        }
    }
}
