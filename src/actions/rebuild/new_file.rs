//! The new database, made beside the live one and filled from the copy.

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::str::Uuid;
use tokio::process::Command;

use super::carried::{CARRIED, Carried, NOW};
use super::{Places, copy, first_entries, old_names};
use crate::models::{ApplianceProfile, ChainStatus};
use crate::services::{AuditGate, stock_figures};
use crate::support::{data_file, on_heap, transaction};

/// Where the new database is until it takes the place of the live one.
pub fn path(places: &Places) -> PathBuf {
    let mut path = places.database.clone().into_os_string();
    path.push(".new");
    path.into()
}

/// Makes it from the copy in `folder`, by order of `owner`. An error leaves no new file behind.
pub async fn make(
    places: &Places,
    folder: &Path,
    owner: Uuid,
    now_ms: i64,
) -> laravel::Result<PathBuf> {
    let new = path(places);
    // A rebuild that was cut off may have left one.
    remove(&new)?;
    let made = made(places, folder, &new, owner, now_ms).await;
    if made.is_err() {
        remove(&new)?;
    }
    made.map(|()| new)
}

/// Removes the new file and its journals, if any are there.
pub fn remove(new: &Path) -> laravel::Result<()> {
    for ending in ["", "-journal", "-wal", "-shm"] {
        let mut file = new.as_os_str().to_owned();
        file.push(ending);
        match fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    Ok(())
}

async fn made(
    places: &Places,
    folder: &Path,
    new: &Path,
    owner: Uuid,
    now_ms: i64,
) -> laravel::Result<()> {
    make_tables(&places.program, new).await?;
    let old = folder.join(copy::DATABASE);
    let on_hand = data_file::reading(&old, on_hand).await?;
    data_file::filling(new, &old, async || {
        ApplianceProfile::sync_shipped().await?;
        transaction::write(async || {
            let older = old_names::are_in("old").await?;
            for carried in CARRIED {
                match old_names::of(carried.table).filter(|_| older) {
                    Some(was) => carry(was.from, &was.carried, now_ms).await?,
                    None => carry(carried.table, carried, now_ms).await?,
                }
            }
            count_from_before().await?;
            on_heap(|| first_entries::write(folder, &on_hand, owner, now_ms)).await
        })
        .await
    })
    .await?;
    data_file::reading(new, check).await
}

/// Runs this program's own migrations on a file of their own, as a new server would.
async fn make_tables(program: &Path, new: &Path) -> laravel::Result<()> {
    let out = Command::new(program)
        .args(["migrate", "--force", "--no-interaction"])
        .env(
            "DATABASE_URL",
            format!("sqlite://{}?mode=rwc", data_file::in_url(new)),
        )
        .stdin(Stdio::null())
        .output()
        .await?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    Err(laravel::Error::msg(format!(
        "The tables of the new database were not made: {}",
        why.trim()
    )))
}

/// Read from tables that may be older than the models.
async fn on_hand() -> laravel::Result<HashMap<Uuid, i64>> {
    let mut units = HashMap::new();
    let shops: Vec<(Uuid,)> = db::query!("SELECT id FROM shops").select_as().await?;
    for (shop,) in shops {
        units.extend(stock_figures::on_hand(shop).await?);
    }
    Ok(units)
}

/// Copies the rows of one table from the table `from`, in the columns that both have.
async fn carry(from_table: &str, carried: &Carried, now_ms: i64) -> laravel::Result<()> {
    let table = carried.table;
    let before = columns(from_table, "old").await?;
    if before.is_empty() {
        return Ok(());
    }
    let (mut into, mut from) = (Vec::new(), Vec::new());
    for column in columns(table, "main").await? {
        let given = |values: &[(&str, &str)]| {
            let found = values.iter().find(|(name, _)| *name == column.name);
            found.map(|(_, value)| value.replace(NOW, &now_ms.to_string()))
        };
        if let Some(value) = given(carried.set) {
            from.push(value);
        } else if before.iter().any(|b| b.name == column.name) {
            from.push(format!("o.\"{}\"", column.name));
        } else if let Some(value) = given(carried.missing) {
            from.push(value);
        } else if column.must_be_given {
            return Err(laravel::Error::msg(format!(
                "The rebuild does not know what to put in {table}.{}.",
                column.name
            )));
        } else {
            continue;
        }
        into.push(format!("\"{}\"", column.name));
    }
    let rows = format!(
        "INSERT {} INTO main.\"{table}\" ({}) SELECT {} FROM old.\"{from_table}\" o WHERE {} {}",
        if carried.made { "OR REPLACE" } else { "" },
        into.join(", "),
        from.join(", "),
        carried.rows,
        // Those that take the place of a row go first: another one may have its name by now.
        if carried.made {
            "ORDER BY o.id <> o.shop_id"
        } else {
            ""
        },
    );
    let connection = db::default_connection()?;
    connection.query(AssertSqlSafe(rows)).statement().await?;
    Ok(())
}

#[derive(db::FromRow)]
struct Column {
    name: String,
    must_be_given: bool,
}

async fn columns(table: &str, schema: &str) -> laravel::Result<Vec<Column>> {
    db::query!(
        "SELECT name, \"notnull\" = 1 AND dflt_value IS NULL AS must_be_given
         FROM pragma_table_info({table}, {schema}) ORDER BY cid"
    )
    .select_as()
    .await
}

/// A tablet numbers its records on; those that only the copy has are not missing, and are not
/// stored again when the tablet sends them once more.
async fn count_from_before() -> laravel::Result<()> {
    db::query!(
        "UPDATE phones SET records_before = MAX(records_before,
             (SELECT COALESCE(MAX(r.seq), 0) FROM old.phone_records r
              WHERE r.phone_id = phones.id))"
    )
    .update()
    .await?;
    db::query!(
        "INSERT INTO earlier_records (phone_id, record_key)
         SELECT phone_id, record_key FROM old.phone_records WHERE 1
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

/// What a server does at its start, which would lock the shop's screens if this went wrong.
async fn check() -> laravel::Result<()> {
    match AuditGate::new(false).verify().await? {
        ChainStatus::Intact { .. } => Ok(()),
        found => Err(laravel::Error::msg(format!(
            "The new database does not fit its own change history: {found:?}."
        ))),
    }
}
