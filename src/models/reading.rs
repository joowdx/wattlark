use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

/// One sample of one channel of a meter. The store keys readings by (channel, ms) and refuses UPDATE and DELETE,
/// so this type offers `record` and reads only.
#[derive(Clone, Debug, PartialEq, Serialize, db::FromRow)]
pub struct Reading {
    pub channel_id: Uuid,
    pub ts_ms: i64,
    pub shop_id: Uuid,
    pub machine_id: Option<Uuid>,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    /// None when the meter has no switch.
    pub relay_on: Option<bool>,
}

impl Reading {
    /// Stores the sample; a second sample for the same channel and millisecond is ignored.
    pub async fn record(&self) -> laravel::Result<bool> {
        let Self {
            channel_id,
            ts_ms,
            shop_id,
            machine_id,
            power_w,
            voltage_v,
            current_a,
            relay_on,
        } = self.clone();
        let rows = db::query!(
            "INSERT OR IGNORE INTO readings
                 (channel_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
             VALUES ({channel_id}, {ts_ms}, {shop_id}, {machine_id}, {power_w}, {voltage_v},
                     {current_a}, {relay_on})"
        )
        .insert()
        .await?;
        Ok(rows.rows_affected() > 0)
    }

    pub async fn latest(channel_id: Uuid) -> laravel::Result<Option<Self>> {
        db::query!(
            "SELECT * FROM readings WHERE channel_id = {channel_id} ORDER BY ts_ms DESC LIMIT 1"
        )
        .select_one_as()
        .await
    }

    /// The newest reading of any channel of the meter.
    pub async fn latest_of_meter(meter: Uuid) -> laravel::Result<Option<Self>> {
        db::query!(
            "SELECT r.* FROM meter_channels c
             JOIN readings r ON r.channel_id = c.id
              AND r.ts_ms = (SELECT max(l.ts_ms) FROM readings l WHERE l.channel_id = c.id)
             WHERE c.meter_id = {meter} ORDER BY r.ts_ms DESC LIMIT 1"
        )
        .select_one_as()
        .await
    }

    /// [`Self::latest`] for every channel of the shop at once.
    pub async fn latest_in(shop: Uuid) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT r.* FROM meter_channels c
             JOIN readings r ON r.channel_id = c.id
              AND r.ts_ms = (SELECT max(l.ts_ms) FROM readings l WHERE l.channel_id = c.id)
             WHERE c.shop_id = {shop}"
        )
        .select_as()
        .await
    }

    /// Samples of one channel in `[from_ms, to_ms)`, oldest first.
    pub async fn between(channel_id: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT * FROM readings
             WHERE channel_id = {channel_id} AND ts_ms >= {from_ms} AND ts_ms < {to_ms}
             ORDER BY ts_ms"
        )
        .select_as()
        .await
    }

    /// The newest sample taken on `machine`, from whichever channel was on it.
    pub async fn latest_of_machine(
        shop_id: Uuid,
        machine_id: Uuid,
    ) -> laravel::Result<Option<Self>> {
        db::query!(
            "SELECT * FROM readings WHERE shop_id = {shop_id} AND machine_id = {machine_id}
             ORDER BY ts_ms DESC LIMIT 1"
        )
        .select_one_as()
        .await
    }

    /// Samples taken on `machine` in `[from_ms, to_ms)`, oldest first. The unary `+` keeps
    /// SQLite off `readings_shop_ts`, which would walk every meter in the shop (008 R8).
    pub async fn of_machine_between(
        shop_id: Uuid,
        machine_id: Uuid,
        from_ms: i64,
        to_ms: i64,
    ) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT * FROM readings
             WHERE machine_id = {machine_id} AND +shop_id = {shop_id}
               AND ts_ms >= {from_ms} AND ts_ms < {to_ms}
             ORDER BY ts_ms"
        )
        .select_as()
        .await
    }
}

/// Raw readings are kept this long, then replaced by minute summaries (001 FR-020).
pub const RAW_KEPT_MS: i64 = 365 * 86_400_000;

/// Retention's reads and its one delete. The database refuses the delete for any reading that is
/// younger than [`RAW_KEPT_MS`] or whose minute has no summary.
impl Reading {
    /// How many readings are stored from `ts_ms` on, and the time of the first.
    pub async fn count_since(ts_ms: i64) -> laravel::Result<(i64, Option<i64>)> {
        let row: Option<(i64, Option<i64>)> =
            db::query!("SELECT count(*), min(ts_ms) FROM readings WHERE ts_ms >= {ts_ms}")
                .select_one_as()
                .await?;
        Ok(row.unwrap_or((0, None)))
    }

    /// Channels with readings before `ts_ms`.
    pub async fn channels_before(ts_ms: i64) -> laravel::Result<Vec<Uuid>> {
        let rows: Vec<(Uuid,)> =
            db::query!("SELECT DISTINCT channel_id FROM readings WHERE ts_ms < {ts_ms}")
                .select_as()
                .await?;
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    /// The channel's last reading before `ts_ms`.
    pub async fn last_before(channel_id: Uuid, ts_ms: i64) -> laravel::Result<Option<Self>> {
        db::query!(
            "SELECT * FROM readings WHERE channel_id = {channel_id} AND ts_ms < {ts_ms}
             ORDER BY ts_ms DESC LIMIT 1"
        )
        .select_one_as()
        .await
    }

    /// The channel's first reading at or after `ts_ms`.
    pub async fn first_from(channel_id: Uuid, ts_ms: i64) -> laravel::Result<Option<Self>> {
        db::query!(
            "SELECT * FROM readings WHERE channel_id = {channel_id} AND ts_ms >= {ts_ms}
             ORDER BY ts_ms LIMIT 1"
        )
        .select_one_as()
        .await
    }

    /// The channel's first reading before `ts_ms`.
    pub async fn first_before(channel_id: Uuid, ts_ms: i64) -> laravel::Result<Option<Self>> {
        db::query!(
            "SELECT * FROM readings WHERE channel_id = {channel_id} AND ts_ms < {ts_ms}
             ORDER BY ts_ms LIMIT 1"
        )
        .select_one_as()
        .await
    }

    /// Deletes the channel's summarised readings in `[from_ms, to_ms)`.
    pub async fn prune(channel_id: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<u64> {
        db::query!(
            "DELETE FROM readings
             WHERE channel_id = {channel_id} AND ts_ms >= {from_ms} AND ts_ms < {to_ms}"
        )
        .delete()
        .await
    }
}
