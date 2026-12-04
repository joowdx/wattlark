use laravel::db;
use serde::Serialize;

/// One sample from one plug. The store keys readings by (plug, ms) and refuses UPDATE and DELETE,
/// so this type offers `record` and reads only.
#[derive(Clone, Debug, PartialEq, Serialize, db::FromRow)]
pub struct Reading {
    pub device_id: i64,
    pub ts_ms: i64,
    pub shop_id: i64,
    pub machine_id: Option<i64>,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub relay_on: bool,
}

impl Reading {
    /// Stores the sample; a second sample for the same plug and millisecond is ignored.
    pub async fn record(&self) -> laravel::Result<bool> {
        let Self {
            device_id,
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
                 (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
             VALUES ({device_id}, {ts_ms}, {shop_id}, {machine_id}, {power_w}, {voltage_v},
                     {current_a}, {relay_on})"
        )
        .insert()
        .await?;
        Ok(rows.rows_affected() > 0)
    }

    pub async fn latest(device_id: i64) -> laravel::Result<Option<Self>> {
        Ok(db::query!(
            "SELECT * FROM readings WHERE device_id = {device_id} ORDER BY ts_ms DESC LIMIT 1"
        )
        .select_one_as()
        .await?)
    }

    /// Samples of one plug in `[from_ms, to_ms)`, oldest first.
    pub async fn between(device_id: i64, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<Self>> {
        Ok(db::query!(
            "SELECT * FROM readings
             WHERE device_id = {device_id} AND ts_ms >= {from_ms} AND ts_ms < {to_ms}
             ORDER BY ts_ms"
        )
        .select_as()
        .await?)
    }
}
