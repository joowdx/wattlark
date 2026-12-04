//! The Plugs and Scan pages' rows (005 contracts/ui-pages.md, AS1-6 to AS1-9).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{PlugResource, ShopStatusResource, StatusState};
use crate::actions::plug_scans::ScannedPlug;
use crate::models::{Assignment, Machine, Plug, Shop};
use crate::services::PlugLive;

/// A registered plug on the Plugs page: the plug, where it answers now and its state.
#[derive(Debug, Serialize)]
pub struct PlugRow {
    #[serde(flatten)]
    pub plug: PlugResource,
    pub ip: Option<String>,
    pub state: StatusState,
}

impl PlugRow {
    pub async fn for_shop(
        shop: &Shop,
        live: &HashMap<i64, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Vec<Self>> {
        let status = ShopStatusResource::load(shop, live, now_ms).await?;
        let mut seen: HashMap<i64, (Option<String>, StatusState)> = status
            .unassigned
            .into_iter()
            .map(|p| (p.device_id, (p.status.ip, p.status.state)))
            .collect();
        for m in status.machines {
            if let Some(id) = m.device_id {
                seen.insert(id, (m.status.ip, m.status.state));
            }
        }
        let plugs = Plug::query()
            .filter(Plug::shop_id.eq(shop.id))
            .order_by(Plug::id)
            .get()
            .await?;
        let open = Assignment::open_in_shop(shop.id).await?;
        Ok(plugs
            .into_iter()
            .map(|p| {
                // A plug on an inactive machine is not on the status board.
                let (ip, state) = seen.remove(&p.id).unwrap_or_else(|| {
                    let state = match live.get(&p.id) {
                        Some(l) if p.enabled => l.state.into(),
                        _ if p.enabled => StatusState::Recording,
                        _ => StatusState::Disabled,
                    };
                    (p.last_ip.clone(), state)
                });
                Self {
                    plug: PlugResource::new(p, &open),
                    ip,
                    state,
                }
            })
            .collect())
    }
}

/// The shop's last scan, as kept between the scan and the results page.
#[derive(Debug, Serialize, Deserialize)]
pub struct ScanResult {
    pub at_ms: i64,
    pub account_id: i64,
    pub target: Option<String>,
    pub found: Vec<FoundRow>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FoundRow {
    pub mac: String,
    pub ip: String,
    pub model: String,
    pub driver: Option<String>,
    #[serde(default)]
    pub registered_device_id: Option<i64>,
    #[serde(default)]
    pub machine_name: Option<String>,
}

impl ScanResult {
    pub fn new(
        at_ms: i64,
        account_id: i64,
        target: Option<String>,
        found: Vec<ScannedPlug>,
    ) -> Self {
        let found = found
            .into_iter()
            .map(|f| FoundRow {
                mac: f.mac,
                ip: f.ip,
                model: f.model,
                driver: f.driver.map(str::to_owned),
                registered_device_id: None,
                machine_name: None,
            })
            .collect();
        Self {
            at_ms,
            account_id,
            target,
            found,
        }
    }

    /// Marks each plug found as registered or not as of now, not as of the scan.
    pub async fn refreshed(mut self, shop: i64) -> laravel::Result<Self> {
        let names: HashMap<i64, String> = Machine::query()
            .filter(Machine::shop_id.eq(shop))
            .get()
            .await?
            .into_iter()
            .map(|m| (m.id, m.name))
            .collect();
        let on: HashMap<i64, i64> = Assignment::open_in_shop(shop)
            .await?
            .into_iter()
            .map(|a| (a.device_id, a.machine_id))
            .collect();
        for f in &mut self.found {
            let plug = Plug::query()
                .filter(Plug::mac.eq(f.mac.clone()))
                .first()
                .await?;
            f.registered_device_id = plug.as_ref().map(|p| p.id);
            f.machine_name = plug
                .and_then(|p| on.get(&p.id))
                .and_then(|m| names.get(m))
                .cloned();
        }
        Ok(self)
    }
}
