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

impl Assignment {
    pub async fn open_for_plug(plug: i64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::device_id.eq(plug))
            .filter(Self::to_ms.is_null())
            .first()
            .await
    }

    pub async fn open_for_machine(machine: i64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::machine_id.eq(machine))
            .filter(Self::to_ms.is_null())
            .first()
            .await
    }

    pub async fn open_in_shop(shop: i64) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::to_ms.is_null())
            .get()
            .await
    }

    /// When the machine's last plug came off, if it ever had one.
    pub async fn last_closed_for_machine(machine: i64) -> laravel::Result<Option<i64>> {
        Ok(Self::query()
            .filter(Self::machine_id.eq(machine))
            .filter(Self::to_ms.is_not_null())
            .order_by(Self::to_ms.desc())
            .first()
            .await?
            .and_then(|a| a.to_ms))
    }
}
