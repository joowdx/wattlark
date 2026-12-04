//! One import run: refusals first, then the copy and its verification in one transaction.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, AnyConnection};

use super::Why;
use super::old_database::{OldDatabase, Table, tables};
use super::report::{Chain, Report, TableCheck};
use super::rows::{self, Layout};
use crate::models::AuditEntry;
use crate::services::storage::StorageMonitor;
use crate::support::instance_lock::{InstanceLock, LockError};

const MB: u64 = 1_048_576;
/// The old session tokens stay behind: the framework keeps its own sessions, and owners sign in
/// again with their passwords (spec 007 Assumptions).
const LEFT_BEHIND: &str = "sessions";

pub struct Request {
    pub source: PathBuf,
    pub data_dir: PathBuf,
    pub key_path: PathBuf,
    pub lock_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Imported,
    Refused(Why, String),
}

pub struct Finished {
    pub outcome: Outcome,
    pub report: Report,
    pub report_path: PathBuf,
}

/// Errors that stop the run before it can say anything useful are `Err` and write no report;
/// every refusal and every import writes one.
pub async fn run(request: &Request, storage: &StorageMonitor) -> laravel::Result<Finished> {
    let shown = request.source.display();
    let source = std::fs::canonicalize(&request.source)
        .ok()
        .filter(|p| p.is_file())
        .ok_or_else(|| fail(format!("source {shown} is not a file")))?;
    let app_db = db::default_connection()?;
    let target = app_db
        .query("SELECT file FROM pragma_database_list WHERE name = 'main'")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    if std::fs::canonicalize(&target).ok().as_ref() == Some(&source) {
        return Err(fail("the target is the source".into()));
    }
    if !tables(&app_db).await?.iter().any(|t| t.name == "audit_log") {
        return Err(fail(format!(
            "{target} has no audit_log; run `migrate` first"
        )));
    }

    let mut report = Report::new(
        source.display().to_string(),
        target,
        crate::support::now_ms(),
    );
    let outcome = import(request, storage, &source, &app_db, &mut report).await?;
    report.finished_ms = Some(crate::support::now_ms());
    report.result = Some(match &outcome {
        Outcome::Imported => "ok",
        Outcome::Refused(why, _) => why.result(),
    });
    let report_path = report.write(&request.data_dir)?;
    Ok(Finished {
        outcome,
        report,
        report_path,
    })
}

async fn import(
    request: &Request,
    storage: &StorageMonitor,
    source: &Path,
    app_db: &AnyConnection,
    report: &mut Report,
) -> laravel::Result<Outcome> {
    let refuse = |why, message: String| Ok(Outcome::Refused(why, message));

    let source_lock = source.with_file_name("wattlark.lock");
    let _source_lock = match lock(&source_lock, "stop the old server first")? {
        Ok(held) => held,
        Err(why) => return refuse(Why::LockHeld, why),
    };
    let same =
        std::fs::canonicalize(&request.lock_path).ok() == std::fs::canonicalize(&source_lock).ok();
    let _target_lock = match same {
        true => None,
        false => match lock(&request.lock_path, "stop it first")? {
            Ok(held) => Some(held),
            Err(why) => return refuse(Why::LockHeld, why),
        },
    };

    let old = OldDatabase::open(source).await?;
    let copying: Vec<Table> = old
        .tables()
        .await?
        .into_iter()
        .filter(|t| t.name != LEFT_BEHIND)
        .collect();
    let ours: Vec<String> = tables(app_db).await?.into_iter().map(|t| t.name).collect();
    for table in copying.iter().filter(|t| ours.contains(&t.name)) {
        if rows::count(app_db, &table.name).await? > 0 {
            let message = format!(
                "target exists; {} already holds {}, so nothing is copied over it",
                report.target, table.name
            );
            return refuse(Why::TargetExists, message);
        }
    }

    let need = 2 * old.size();
    match storage.free_bytes() {
        Ok(free) if free >= need => {}
        free => {
            let free = free.map_or("unknown".into(), |f| (f / MB).to_string());
            let dir = request.data_dir.display();
            let message = format!(
                "not enough free space in {dir}: need {} MB, {free} MB free",
                need.div_ceil(MB)
            );
            return refuse(Why::DiskSpace, message);
        }
    }

    let before = old.chain().await?;
    report.chain_before = Some(before);
    if let Some(seq) = before.first_bad_seq {
        return refuse(
            Why::ChainBroken,
            format!("audit chain breaks at seq {seq}; nothing written"),
        );
    }
    if let Some(why) = old.key_mismatch(&request.key_path).await? {
        return refuse(Why::KeyMismatch, format!("{why}; nothing written"));
    }

    let mut layouts = Vec::with_capacity(copying.len());
    for table in &copying {
        let layout = Layout::of(&old.conn, &table.name).await?;
        let check = TableCheck {
            rows_source: rows::count(&old.conn, &table.name).await?,
            rows_target: None,
            sha256_source: rows::checksum(&old.conn, &layout).await?,
            sha256_target: None,
        };
        report.tables.insert(table.name.clone(), check);
        layouts.push(layout);
    }
    if let Some(left) = old.tables().await?.iter().find(|t| t.name == LEFT_BEHIND) {
        report.skipped =
            BTreeMap::from([(left.name.clone(), rows::count(&old.conn, &left.name).await?)]);
    }

    let copied = db::transaction(async |_| {
        for (table, layout) in copying.iter().zip(&layouts) {
            // Tables only the old server had, such as its own migration history, come across too.
            if !ours.contains(&table.name) {
                app_db
                    .query(AssertSqlSafe(table.sql.clone()))
                    .statement()
                    .await?;
            }
            rows::copy(&old.conn, app_db, layout).await?;
        }
        let problems = verify(app_db, before, &layouts, report).await?;
        match problems.is_empty() {
            true => Ok(()),
            false => Err(Mismatch(problems.join("; ")).into()),
        }
    })
    .await;
    match copied {
        Ok(()) => Ok(Outcome::Imported),
        Err(e) => match e.downcast_ref::<Mismatch>() {
            Some(m) => refuse(Why::Mismatch, format!("{m}; rolled back, nothing written")),
            None => Err(e),
        },
    }
}

/// The copy against the source: the chain, then every table's count and checksum.
async fn verify(
    app_db: &AnyConnection,
    before: Chain,
    layouts: &[Layout],
    report: &mut Report,
) -> laravel::Result<Vec<String>> {
    let mut problems = Vec::new();
    let after = Chain::of(
        AuditEntry::verify_chain().await?,
        rows::count(app_db, "audit_log").await?,
    );
    report.chain_after = Some(after);
    if let Some(seq) = after.first_bad_seq {
        problems.push(format!("audit chain breaks at seq {seq} after copy"));
    } else if after.length != before.length {
        let (a, b) = (after.length, before.length);
        problems.push(format!(
            "audit chain has {a} entries after copy, {b} before"
        ));
    }
    for layout in layouts {
        let name = &layout.table;
        let rows_target = rows::count(app_db, name).await?;
        let sha256_target = rows::checksum(app_db, &layout.renamed()).await?;
        let Some(check) = report.tables.get_mut(name) else {
            continue;
        };
        if rows_target != check.rows_source {
            let s = check.rows_source;
            problems.push(format!(
                "table {name}: {s} rows in the source, {rows_target} in the copy"
            ));
        } else if sha256_target != check.sha256_source {
            problems.push(format!("table {name}: checksum differs"));
        }
        check.rows_target = Some(rows_target);
        check.sha256_target = Some(sha256_target);
    }
    Ok(problems)
}

/// The held lock, or why it is held by someone else.
fn lock(path: &Path, then: &str) -> laravel::Result<Result<InstanceLock, String>> {
    match InstanceLock::acquire(path) {
        Ok(held) => Ok(Ok(held)),
        Err(LockError::Held(_)) => {
            let dir = path.parent().unwrap_or(path).display();
            let shown = path.display();
            Ok(Err(format!(
                "a server is using {dir} (lock {shown} is held): {then}"
            )))
        }
        Err(e) => Err(fail(e.to_string())),
    }
}

fn fail(message: String) -> laravel::Error {
    laravel::Error::msg(message)
}

/// Rolls the copy back; carries what differed.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
struct Mismatch(String);
