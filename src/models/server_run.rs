use laravel::db;
use laravel::model::{create, model};
use laravel::str::Uuid;

/// One run of the server process. Only `heartbeat_ms` ever changes, so the next start knows when
/// this run was last alive (001 research R7).
#[model]
pub struct ServerRun {
    pub id: Uuid,
    pub started_ms: i64,
    pub heartbeat_ms: i64,
    pub version: String,
}

impl ServerRun {
    pub async fn start(now_ms: i64) -> laravel::Result<Self> {
        create!(ServerRun {
            started_ms: now_ms,
            heartbeat_ms: now_ms,
            version: env!("CARGO_PKG_VERSION").to_owned(),
        })
        .await
    }

    /// The previous run's last heartbeat.
    pub async fn last_heartbeat() -> laravel::Result<Option<i64>> {
        let last = Self::query()
            .order_by(Self::started_ms.desc())
            .first()
            .await?;
        Ok(last.map(|r| r.heartbeat_ms))
    }

    /// When the current run started.
    pub async fn latest_start() -> laravel::Result<Option<i64>> {
        let last = Self::query()
            .order_by(Self::started_ms.desc())
            .first()
            .await?;
        Ok(last.map(|r| r.started_ms))
    }

    pub async fn beat(id: Uuid, now_ms: i64) -> laravel::Result<()> {
        db::query!("UPDATE server_runs SET heartbeat_ms = {now_ms} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }
}
