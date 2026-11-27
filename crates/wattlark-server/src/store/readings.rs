//! Readings (data-model.md readings). Inserted only by the writer task.

use sqlx::SqliteConnection;
use wattlark_core::{DeviceId, Reading, ShopId};

/// Inserts one reading tagged with its shop and the machine the device was assigned to at
/// `reading.ts_ms` according to machine_devices (`from_ms <= ts < to_ms`), so a reading taken
/// with a stale poller configuration is still attributed correctly. A second reading for the
/// same device and millisecond is ignored.
pub async fn insert(
    conn: &mut SqliteConnection,
    device: DeviceId,
    shop: ShopId,
    r: &Reading,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO readings
           (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
         VALUES (?1, ?2, ?3,
                 (SELECT machine_id FROM machine_devices
                  WHERE device_id = ?1 AND from_ms <= ?2 AND (to_ms IS NULL OR to_ms > ?2)
                  ORDER BY from_ms DESC LIMIT 1),
                 ?4, ?5, ?6, ?7)",
    )
    .bind(device.0)
    .bind(r.ts_ms)
    .bind(shop.0)
    .bind(r.power_w)
    .bind(r.voltage_v)
    .bind(r.current_a)
    .bind(r.relay_on)
    .execute(conn)
    .await?;
    Ok(())
}
