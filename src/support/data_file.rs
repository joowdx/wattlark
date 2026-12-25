//! A database file that is not the server's own: the one a rebuild reads, and the one it makes.

use std::path::{Path, PathBuf};

use laravel::config::database::{ConnectionConfig, Source};
use laravel::db;
use laravel::db::sqlx::sqlite::SqliteConnectOptions;
use laravel::db::sqlx::{AssertSqlSafe, ConnectOptions, Connection, query};

/// Its name among the connections while work is done on it.
const NAME: &str = "data-file";

/// The file that the server keeps the shop's data in, whether or not it can be read.
pub fn of_the_server() -> laravel::Result<PathBuf> {
    let connections = db::manager();
    let server = connections.configuration(&connections.default_connection_name())?;
    let options = match server.source {
        Source::Sqlite(options) => options,
        // What follows the file's name is for the framework to read.
        Source::Url(url) => url.split('?').next().unwrap_or_default().parse()?,
        _ => return Err(laravel::Error::msg("The shop's data is not in a file.")),
    };
    let base = &laravel::config().app.base_path;
    Ok(base.join(options.get_filename()))
}

/// `work` with every query going to the file at `path`, which it cannot change.
pub async fn reading<T>(
    path: &Path,
    work: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    let options = SqliteConnectOptions::new().filename(path).read_only(true);
    on(ConnectionConfig::sqlite(options), work).await
}

/// `work` with every query going to the file at `path`, and to the tables of the one at `old` when
/// they are named `old.…`. It cannot change that one.
pub async fn filling<T>(
    path: &Path,
    old: &Path,
    work: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    let options = SqliteConnectOptions::new().filename(path);
    let old = format!("file:{}?mode=ro", in_url(old)).replace('\'', "''");
    let attach = AssertSqlSafe(format!("ATTACH DATABASE '{old}' AS old"));
    on(ConnectionConfig::sqlite(options).initialize(attach), work).await
}

/// Writes into the file at `path` what its journal still holds, and removes the journal. `false`
/// when another program has the file open.
pub async fn put_journal_away(path: &Path) -> laravel::Result<bool> {
    // Not through `on`: a pool can return before its connections have let go of the file.
    let mut file = SqliteConnectOptions::new().filename(path).connect().await?;
    let put_away = query("PRAGMA wal_checkpoint(TRUNCATE)").execute(&mut file);
    put_away.await?;
    file.close().await?;
    let is_gone = |ending: &str| {
        let mut journal = path.as_os_str().to_owned();
        journal.push(ending);
        !Path::new(&journal).exists()
    };
    Ok(["-journal", "-wal", "-shm"].into_iter().all(is_gone))
}

/// `path` as it is written in a URL.
pub fn in_url(path: &Path) -> String {
    let path = path.display().to_string();
    path.replace('%', "%25")
        .replace('?', "%3f")
        .replace('#', "%23")
}

/// `work` with every query going to what `config` names. The file is closed when it returns.
async fn on<T>(
    config: ConnectionConfig,
    work: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    db::manager().add_connection(NAME, config);
    let done = db::using_connection(NAME, Box::pin(work())).await;
    db::connection(NAME)?.close().await;
    db::manager().remove_connection(NAME);
    done
}
