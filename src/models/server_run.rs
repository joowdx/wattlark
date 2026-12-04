use laravel::db;
use laravel::model::{create, model};

/// One run of the server process. Only `heartbeat_ms` ever changes, so the next start knows when
/// this run was last alive (001 research R7).
#[model]
pub struct ServerRun {
    pub id: i64,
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
        let last = Self::query().order_by(Self::id.desc()).first().await?;
        Ok(last.map(|r| r.heartbeat_ms))
    }

    /// The first run started at or after `ms`.
    pub async fn first_from(ms: i64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::started_ms.ge(ms))
            .order_by(Self::id)
            .first()
            .await
    }

    pub async fn beat(id: i64, now_ms: i64) -> laravel::Result<()> {
        db::query!("UPDATE server_runs SET heartbeat_ms = {now_ms} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }
}
