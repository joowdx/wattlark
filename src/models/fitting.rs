use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;

use crate::models::{Machine, Meter};

/// A meter fitted to a machine from `from_ms` until `to_ms` (open while `None`).
#[model(table = "machine_devices")]
pub struct Fitting {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub machine_id: Uuid,
    pub device_id: Uuid,
    pub from_ms: i64,
    pub to_ms: Option<i64>,

    #[belongs_to]
    pub machine: BelongsTo<Machine>,
    #[belongs_to(foreign_key = "device_id")]
    pub meter: BelongsTo<Meter>,
}

impl Fitting {
    pub async fn open_for_meter(meter: Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::device_id.eq(meter))
            .filter(Self::to_ms.is_null())
            .first()
            .await
    }

    pub async fn open_for_machine(machine: Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine))
            .filter(Self::to_ms.is_null())
            .first()
            .await
    }

    pub async fn open_in_shop(shop: Uuid) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::to_ms.is_null())
            .get()
            .await
    }

    /// When the machine's last meter came off, if it ever had one.
    pub async fn last_closed_for_machine(machine: Uuid) -> laravel::Result<Option<i64>> {
        Ok(Self::query()
            .filter(Self::machine_id.eq(machine))
            .filter(Self::to_ms.is_not_null())
            .order_by(Self::to_ms.desc())
            .first()
            .await?
            .and_then(|a| a.to_ms))
    }
}
