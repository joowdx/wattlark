//! The old server's database, opened read-only so the file stays byte-identical.

use std::path::{Path, PathBuf};

use laravel::config::database::ConnectionConfig;
use laravel::db::sqlx::sqlite::SqliteConnectOptions;
use laravel::db::{self, AnyConnection};

use super::report::Chain;
use crate::models::AuditEntry;
use crate::services::SecretBox;

pub struct OldDatabase {
    pub conn: AnyConnection,
    path: PathBuf,
}

/// A table and the SQL that created it, in creation order, so parents come before the tables
/// that reference them.
pub struct Table {
    pub name: String,
    pub sql: String,
}

impl OldDatabase {
    pub async fn open(path: &Path) -> laravel::Result<Self> {
        let options = SqliteConnectOptions::new().filename(path).read_only(true);
        let conn = db::manager().connect(ConnectionConfig::sqlite(options))?;
        let old = Self {
            conn,
            path: path.to_owned(),
        };
        let tables = tables(&old.conn)
            .await
            .map_err(|e| laravel::Error::msg(format!("cannot read {}: {e}", path.display())))?;
        if !tables.iter().any(|t| t.name == "audit_log") {
            return Err(laravel::Error::msg(format!(
                "{} is not a wattlark database (no audit_log)",
                path.display()
            )));
        }
        Ok(old)
    }

    pub async fn tables(&self) -> laravel::Result<Vec<Table>> {
        tables(&self.conn).await
    }

    pub async fn chain(&self) -> laravel::Result<Chain> {
        let entries = (self.conn)
            .query("SELECT * FROM audit_log ORDER BY seq")
            .select_as::<AuditEntry>()
            .await?;
        Ok(Chain::of(
            AuditEntry::verify(&entries),
            entries.len() as i64,
        ))
    }

    /// Why the master key at `key_path` cannot open every sealed vendor password, if it cannot.
    /// The key is never created here: a missing key is a mismatch.
    pub async fn key_mismatch(&self, key_path: &Path) -> laravel::Result<Option<String>> {
        let shown = key_path.display();
        if !key_path.exists() {
            return Ok(Some(format!(
                "master key does not match: {shown} does not exist"
            )));
        }
        let secrets = match SecretBox::load_or_create(key_path) {
            Ok((secrets, _)) => secrets,
            Err(e) => return Ok(Some(format!("master key does not match: {e}"))),
        };
        let sealed = (self.conn)
            .query("SELECT id, password_ct, password_nonce FROM vendor_accounts ORDER BY id")
            .select()
            .await?;
        for row in &sealed {
            let id: i64 = row.try_get(0)?;
            let (ct, nonce): (Vec<u8>, Vec<u8>) = (row.try_get(1)?, row.try_get(2)?);
            if secrets.open(id, &ct, &nonce).is_err() {
                return Ok(Some(format!(
                    "master key does not match: vendor account {id} cannot be decrypted with {shown}"
                )));
            }
        }
        Ok(None)
    }

    /// The file and its write-ahead log, which a copy must hold room for.
    pub fn size(&self) -> u64 {
        let len = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
        let mut wal = self.path.clone().into_os_string();
        wal.push("-wal");
        len(&self.path) + len(Path::new(&wal))
    }
}

/// Ordinary tables, SQLite's own left out.
pub async fn tables(conn: &AnyConnection) -> laravel::Result<Vec<Table>> {
    let rows = conn
        .query(
            "SELECT name, sql FROM sqlite_master WHERE type = 'table' \
             AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY rowid",
        )
        .select()
        .await?;
    rows.iter()
        .map(|r| {
            Ok(Table {
                name: r.try_get(0)?,
                sql: r.try_get(1)?,
            })
        })
        .collect()
}
