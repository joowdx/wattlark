//! Bootstrap configuration and the single-instance lock (research.md R12, FR-019).
//!
//! Only three environment variables are read; shops, accounts and devices live in the database.

use std::fs::{File, OpenOptions};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

pub const DEFAULT_BIND: &str = "0.0.0.0:8720";
pub const SETUP_PORT: u16 = 8720;

#[derive(Debug, Clone)]
pub struct Config {
    /// `WATTLARK_DB`, default `data/wattlark.db`.
    pub db_path: PathBuf,
    /// `WATTLARK_BIND`, default `0.0.0.0:8720`. Used once an owner exists.
    pub bind: SocketAddr,
    /// `WATTLARK_KEY`, default `data/master.key`.
    pub key_path: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("WATTLARK_BIND is not a socket address: {0:?}")]
    Bind(String),
    #[error(
        "another wattlark server is using {0} (lock {1} is held); only one server may poll the plugs"
    )]
    Locked(String, String),
    #[error("cannot open lock file {0}: {1}")]
    LockFile(String, std::io::Error),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let bind_s = get("WATTLARK_BIND").unwrap_or_else(|| DEFAULT_BIND.into());
        let bind = bind_s.parse().map_err(|_| ConfigError::Bind(bind_s))?;
        Ok(Self {
            db_path: get("WATTLARK_DB").map_or_else(|| "data/wattlark.db".into(), PathBuf::from),
            bind,
            key_path: get("WATTLARK_KEY").map_or_else(|| "data/master.key".into(), PathBuf::from),
        })
    }

    /// Directory holding the database; the lock file lives there.
    pub fn data_dir(&self) -> PathBuf {
        match self.db_path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
            _ => PathBuf::from("."),
        }
    }
}

/// Exclusive lock on `<data dir>/wattlark.lock`, held for the life of the process.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    pub fn acquire(data_dir: &Path) -> Result<Self, ConfigError> {
        let path = data_dir.join("wattlark.lock");
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| ConfigError::LockFile(path.display().to_string(), e))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(_) => Err(ConfigError::Locked(
                data_dir.display().to_string(),
                path.display().to_string(),
            )),
        }
    }
}
