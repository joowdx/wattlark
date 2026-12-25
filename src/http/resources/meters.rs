use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Fitting, Meter};

/// `meter = {id, shop_id, mac, driver, model|null, account_id, last_ip, enabled,
/// machine_id|null}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct MeterResource {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub mac: String,
    pub driver: String,
    pub model: Option<String>,
    pub account_id: Uuid,
    pub last_ip: Option<String>,
    pub enabled: bool,
    pub machine_id: Option<Uuid>,
}

impl MeterResource {
    /// `open` holds the shop's open assignments; the meter's own gives its machine.
    pub fn new(meter: Meter, open: &[Fitting]) -> Self {
        let machine_id = open
            .iter()
            .find(|a| a.device_id == meter.id)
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
            machine_id,
        }
    }

    pub async fn load(meter: Meter) -> laravel::Result<Self> {
        let open = Fitting::open_for_meter(meter.id).await?;
        Ok(Self::new(meter, open.as_slice()))
    }
}
