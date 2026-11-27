//! Readings (data-model.md readings). Inserted only by the writer task.

use sqlx::SqliteConnection;
use wattlark_core::{DeviceId, MachineId, Reading, ShopId};

/// Inserts one reading tagged with its shop and the machine the device was assigned to at
/// `reading.ts_ms`. A second reading for the same device and millisecond is ignored.
pub async fn insert(
    conn: &mut SqliteConnection,
    device: DeviceId,
    shop: ShopId,
    machine: Option<MachineId>,
    r: &Reading,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO readings
           (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(device.0)
    .bind(r.ts_ms)
    .bind(shop.0)
    .bind(machine.map(|m| m.0))
    .bind(r.power_w)
    .bind(r.voltage_v)
    .bind(r.current_a)
    .bind(r.relay_on)
    .execute(conn)
    .await?;
    Ok(())
}
