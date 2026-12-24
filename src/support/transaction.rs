//! The one way actions and services open a transaction: `write` waits its turn beside the
//! recorder and other saves instead of failing, and `read` sees one moment of the store.

use laravel::db;

/// Each attempt on SQLite already waits for the busy timeout, so more would only hold up a
/// request that is not going to succeed.
const ATTEMPTS: u32 = 3;

/// Runs `work` in one transaction. A lock or deadlock error runs it again from the start, so
/// `work` changes nothing but the database; tell the recorder or the live feed after it returns.
pub async fn write<T>(
    work: impl AsyncFnOnce() -> laravel::Result<T> + Clone,
) -> laravel::Result<T> {
    db::transaction_with_attempts(ATTEMPTS, async move |_| {
        take_write_lock().await?;
        work().await
    })
    .await
}

/// Runs the queries of `work` on one snapshot, so rows saved meanwhile are in all of them or in
/// none. It holds up no writer. SQLite only: PostgreSQL would need REPEATABLE READ for this.
pub async fn read<T>(work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    db::transaction(async |_| work().await).await
}

/// SQLite waits for another write only at a transaction's first statement. A transaction that
/// has read fails at once instead, and so can every retry while a long write goes on. This
/// changes no row; it makes the first statement a write, so what `work` reads stays current.
async fn take_write_lock() -> laravel::Result<()> {
    db::query!("UPDATE server_runs SET heartbeat_ms = heartbeat_ms WHERE 1 = 0")
        .update()
        .await?;
    Ok(())
}
