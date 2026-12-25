use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Fitting, Meter, MeterChannel};

/// `meter = {id, shop_id, mac, driver, model, account_id|null, last_ip, enabled,
/// channel_id, machine_id|null}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct MeterResource {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub mac: String,
    pub driver: String,
    pub model: String,
    pub account_id: Option<Uuid>,
    pub last_ip: Option<String>,
    pub enabled: bool,
    /// What a machine is fitted with: the meter's first channel.
    pub channel_id: Option<Uuid>,
    pub machine_id: Option<Uuid>,
}

impl MeterResource {
    /// `channels` are the meter's; `open` holds the shop's open assignments, where those of its
    /// channels give its machine.
    pub fn new(meter: Meter, channels: &[MeterChannel], open: &[Fitting]) -> Self {
        let machine_id = open
            .iter()
            .find(|a| channels.iter().any(|c| c.id == a.channel_id))
            .map(|a| a.machine_id);
        Self {
            id: meter.id,
            shop_id: meter.shop_id,
            mac: meter.mac,
            driver: meter.driver,
            model: meter.model,
            account_id: meter.account_id,
            last_ip: meter.last_ip,
            enabled: meter.enabled,
            channel_id: channels.first().map(|c| c.id),
            machine_id,
        }
    }

    pub async fn load(meter: Meter) -> laravel::Result<Self> {
        let channels = MeterChannel::of(meter.id).await?;
        let open = Fitting::open_for_meter(meter.id).await?;
        Ok(Self::new(meter, &channels, &open))
    }

    /// The shop's meters, the oldest first.
    pub async fn listed(shop: Uuid, open: &[Fitting]) -> laravel::Result<Vec<Self>> {
        let meters = Meter::query()
            .filter(Meter::shop_id.eq(shop))
            .order_by(Meter::created_ms)
            .order_by(Meter::mac)
            .get()
            .await?;
        let channels = MeterChannel::by_meter(shop).await?;
        Ok(meters
            .into_iter()
            .map(|meter| {
                let own = channels.get(&meter.id).map_or(&[][..], Vec::as_slice);
                Self::new(meter, own, open)
            })
            .collect())
    }
}
