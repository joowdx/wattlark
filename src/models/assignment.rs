use laravel::model::{BelongsTo, model};

use crate::models::{Machine, Plug};

/// A plug fitted to a machine from `from_ms` until `to_ms` (open while `None`).
#[model(table = "machine_devices")]
pub struct Assignment {
    pub id: i64,
    pub shop_id: i64,
    pub machine_id: i64,
    pub device_id: i64,
    pub from_ms: i64,
    pub to_ms: Option<i64>,

    #[belongs_to]
    pub machine: BelongsTo<Machine>,
    #[belongs_to(foreign_key = "device_id")]
    pub plug: BelongsTo<Plug>,
}
