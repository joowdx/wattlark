//! The Migration run report, `<data dir>/import-<YYYYMMDDTHHMMSSZ>.json` (data-model.md).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::ChainStatus;

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub source: String,
    pub target: String,
    pub started_ms: i64,
    pub finished_ms: Option<i64>,
    pub chain_before: Option<Chain>,
    pub chain_after: Option<Chain>,
    pub tables: BTreeMap<String, TableCheck>,
    /// Tables left behind, with their row counts: the old session tokens.
    pub skipped: BTreeMap<String, i64>,
    pub result: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Chain {
    pub ok: bool,
    pub length: i64,
    pub first_bad_seq: Option<i64>,
}

impl Chain {
    /// `rows` is the table's count, the length a broken chain is reported with.
    pub fn of(status: ChainStatus, rows: i64) -> Self {
        match status {
            ChainStatus::Intact { entries } => Self {
                ok: true,
                length: entries as i64,
                first_bad_seq: None,
            },
            ChainStatus::Broken { first_bad_seq } => Self {
                ok: false,
                length: rows,
                first_bad_seq: Some(first_bad_seq),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TableCheck {
    pub rows_source: i64,
    pub rows_target: Option<i64>,
    pub sha256_source: String,
    pub sha256_target: Option<String>,
}

impl Report {
    pub fn new(source: String, target: String, started_ms: i64) -> Self {
        Self {
            source,
            target,
            started_ms,
            finished_ms: None,
            chain_before: None,
            chain_after: None,
            tables: BTreeMap::new(),
            skipped: BTreeMap::new(),
            result: None,
        }
    }

    /// Writes the finished report into `dir`, never over an earlier one.
    pub fn write(&self, dir: &Path) -> std::io::Result<PathBuf> {
        let stamp = Timestamp::from_millisecond(self.started_ms)
            .unwrap_or(Timestamp::UNIX_EPOCH)
            .strftime("%Y%m%dT%H%M%SZ")
            .to_string();
        std::fs::create_dir_all(dir)?;
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        for n in 1.. {
            let name = match n {
                1 => format!("import-{stamp}.json"),
                n => format!("import-{stamp}-{n}.json"),
            };
            let path = dir.join(name);
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    std::io::Write::write_all(&mut file, json.as_bytes())?;
                    return Ok(path);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        unreachable!("an unused report name is always found")
    }
}

/// When the last successful import into this server finished, from the reports in `dir`. The
/// runs before it are the old server's.
pub fn last_imported_ms(dir: &Path) -> std::io::Result<Option<i64>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut last = None;
    for entry in entries {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if !name.starts_with("import-") || !name.ends_with(".json") {
            continue;
        }
        let Ok(report) = serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path)?) else {
            continue;
        };
        if report["result"] == "ok" {
            last = last.max(report["finished_ms"].as_i64());
        }
    }
    Ok(last)
}
