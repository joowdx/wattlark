//! A database file that is not the server's own: the one a rebuild reads, and the one it makes.

use std::path::Path;

use laravel::config::database::ConnectionConfig;
use laravel::db;
use laravel::db::sqlx::sqlite::SqliteConnectOptions;

/// Its name among the connections while work is done on it.
const NAME: &str = "data-file";

/// `work` with every query going to the file at `path`, which it cannot change.
pub async fn reading<T>(
    path: &Path,
    work: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    let options = SqliteConnectOptions::new().filename(path).read_only(true);
    on(ConnectionConfig::sqlite(options), work).await
}

/// `work` with every query going to what `config` names. The file is closed when it returns.
async fn on<T>(
    config: ConnectionConfig,
    work: impl AsyncFnOnce() -> laravel::Result<T>,
) -> laravel::Result<T> {
    db::manager().add_connection(NAME, config);
    let done = db::using_connection(NAME, work()).await;
    db::connection(NAME)?.close().await;
    db::manager().remove_connection(NAME);
    done
}
