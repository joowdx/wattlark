use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;

/// One channel's summary of one minute, kept forever once its raw readings are pruned (001 FR-020).
/// The store refuses UPDATE and DELETE, so this type offers `store` and reads only.
#[derive(Clone, Debug, PartialEq, Serialize, db::FromRow)]
pub struct ReadingMinute {
    pub channel_id: Uuid,
    pub minute_ms: i64,
    pub shop_id: Uuid,
    pub machine_id: Option<Uuid>,
    pub samples: i64,
    pub power_avg_w: f64,
    pub power_min_w: f64,
    pub power_max_w: f64,
    pub voltage_avg_v: Option<f64>,
    pub current_avg_a: Option<f64>,
    pub energy_wh: f64,
    /// None when no reading of the minute knew of a switch.
    pub relay_off_any: Option<bool>,
}

impl ReadingMinute {
    /// Stores the summary; a minute already summarised is left as it is.
    pub async fn store(&self) -> laravel::Result<bool> {
        let Self {
            channel_id,
            minute_ms,
            shop_id,
            machine_id,
            samples,
            power_avg_w,
            power_min_w,
            power_max_w,
            voltage_avg_v,
            current_avg_a,
            energy_wh,
            relay_off_any,
        } = self.clone();
        let rows = db::query!(
            "INSERT OR IGNORE INTO readings_minute (channel_id, minute_ms, shop_id, machine_id,
                 samples, power_avg_w, power_min_w, power_max_w, voltage_avg_v, current_avg_a,
                 energy_wh, relay_off_any)
             VALUES ({channel_id}, {minute_ms}, {shop_id}, {machine_id}, {samples}, {power_avg_w},
                     {power_min_w}, {power_max_w}, {voltage_avg_v}, {current_avg_a}, {energy_wh},
                     {relay_off_any})"
        )
        .insert()
        .await?;
        Ok(rows.rows_affected() > 0)
    }

    /// A channel's summaries in `[from_ms, to_ms)`, oldest first.
    pub async fn between(channel_id: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT * FROM readings_minute
             WHERE channel_id = {channel_id} AND minute_ms >= {from_ms} AND minute_ms < {to_ms}
             ORDER BY minute_ms"
        )
        .select_as()
        .await
    }
}
