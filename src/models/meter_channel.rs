use std::collections::HashMap;

use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;

use crate::models::Meter;

/// One load that a meter measures: `number` as its maker counts it, from 1. Its rows are made with
/// the meter; the store refuses to delete one or to change anything but `reversed`.
#[model]
pub struct MeterChannel {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub meter_id: Uuid,
    pub number: i64,
    /// The clamp sits the other way round, so its power has the other sign.
    #[default]
    pub reversed: bool,

    #[belongs_to]
    pub meter: BelongsTo<Meter>,
}

impl MeterChannel {
    /// The channels of one meter, by number.
    pub async fn of(meter: Uuid) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::meter_id.eq(meter))
            .order_by(Self::number)
            .get()
            .await
    }

    /// The channels of the shop's meters by meter, each by number.
    pub async fn by_meter(shop: Uuid) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let all = Self::query()
            .filter(Self::shop_id.eq(shop))
            .order_by(Self::number)
            .get()
            .await?;
        let mut by_meter: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for channel in all {
            by_meter.entry(channel.meter_id).or_default().push(channel);
        }
        Ok(by_meter)
    }

    /// The meters that these channels belong to, each once.
    pub async fn meters_of(channels: &[Uuid]) -> laravel::Result<Vec<Uuid>> {
        let mut meters = Vec::new();
        for id in channels {
            if let Some(channel) = Self::find(*id).await? {
                meters.push(channel.meter_id);
            }
        }
        meters.sort_unstable();
        meters.dedup();
        Ok(meters)
    }
}
