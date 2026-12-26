use laravel::db;
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;

use crate::models::{Machine, MeterChannel};

/// A channel of a meter that measures a machine from `from_ms` until `to_ms` (open while `None`).
#[model(table = "machine_channels")]
pub struct Fitting {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub machine_id: Uuid,
    pub channel_id: Uuid,
    pub from_ms: i64,
    pub to_ms: Option<i64>,

    #[belongs_to]
    pub machine: BelongsTo<Machine>,
    #[belongs_to]
    pub channel: BelongsTo<MeterChannel>,
}

impl Fitting {
    pub async fn open_for_channel(channel: Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::channel_id.eq(channel))
            .filter(Self::to_ms.is_null())
            .first()
            .await
    }

    /// The machines that the meter's channels measure now, by channel number.
    pub async fn open_for_meter(meter: Uuid) -> laravel::Result<Vec<Self>> {
        db::query!(
            "SELECT m.* FROM machine_channels m JOIN meter_channels c ON c.id = m.channel_id
             WHERE c.meter_id = {meter} AND m.to_ms IS NULL ORDER BY c.number"
        )
        .select_as()
        .await
    }

    /// The machine that the meter measures, when it measures exactly one.
    pub async fn only_machine_of(meter: Uuid) -> laravel::Result<Option<Uuid>> {
        Ok(Self::only_machine(&Self::open_for_meter(meter).await?))
    }

    /// The machine of `open` when it is exactly one.
    pub fn only_machine(open: &[Self]) -> Option<Uuid> {
        match open {
            [one] => Some(one.machine_id),
            _ => None,
        }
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

    /// Open and closed ones, the oldest first.
    pub async fn all_in_shop(shop: Uuid) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .order_by(Self::from_ms)
            .get()
            .await
    }

    /// When the machine's last channel came off, if it ever had one.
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
