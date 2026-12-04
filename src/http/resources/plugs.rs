use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Assignment, Plug};

/// `device = {id, shop_id, mac, driver, model|null, account_id, last_ip, enabled,
/// machine_id|null}` (001 http-api.md).
#[derive(Debug, Serialize)]
pub struct PlugResource {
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

impl PlugResource {
    /// `open` holds the shop's open assignments; the plug's own gives its machine.
    pub fn new(plug: Plug, open: &[Assignment]) -> Self {
        let machine_id = open
            .iter()
            .find(|a| a.device_id == plug.id)
            .map(|a| a.machine_id);
        Self {
            id: plug.id,
            shop_id: plug.shop_id,
            mac: plug.mac,
            driver: plug.driver,
            model: plug.model,
            account_id: plug.account_id,
            last_ip: plug.last_ip,
            enabled: plug.enabled,
            machine_id,
        }
    }

    pub async fn load(plug: Plug) -> laravel::Result<Self> {
        let open = Assignment::open_for_plug(plug.id).await?;
        Ok(Self::new(plug, open.as_slice()))
    }
}
