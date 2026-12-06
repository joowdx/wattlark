//! The Plugs and Scan pages' rows (005 contracts/ui-pages.md, AS1-6 to AS1-9).

use laravel::str::Uuid;
use serde::Serialize;

use super::{PlugResource, StatusState, labels};
use crate::actions::plug_scans::LatestScan;
use crate::actions::plug_states::ShopPlugs;

/// A registered plug on the Plugs page: the plug, where it answers now and its state.
#[derive(Debug, Serialize)]
pub struct PlugRow {
    #[serde(flatten)]
    pub plug: PlugResource,
    pub ip: Option<String>,
    pub state: StatusState,
    /// The state in words, by the gap cause's side (009 US5).
    pub word: &'static str,
}

impl PlugRow {
    pub fn all(shop: ShopPlugs) -> Vec<Self> {
        shop.plugs
            .into_iter()
            .map(|(p, s)| Self {
                plug: PlugResource::new(p, &shop.fitted),
                ip: s.ip,
                word: labels::plug_state(s.state, s.gap_cause),
                state: s.state,
            })
            .collect()
    }
}

/// The shop's latest scan.
#[derive(Debug, Serialize)]
pub struct ScanResult {
    pub at_ms: i64,
    pub account_id: Uuid,
    pub target: Option<String>,
    pub found: Vec<FoundRow>,
}

#[derive(Debug, Serialize)]
pub struct FoundRow {
    pub mac: String,
    pub ip: String,
    pub model: String,
    pub driver: Option<String>,
    pub registered_device_id: Option<Uuid>,
    pub machine_name: Option<String>,
}

impl From<LatestScan> for ScanResult {
    fn from(scan: LatestScan) -> Self {
        let found = scan
            .found
            .into_iter()
            .map(|f| FoundRow {
                machine_name: f
                    .registered_device_id
                    .and_then(|id| scan.machine_names.get(&id).cloned()),
                mac: f.mac,
                ip: f.ip,
                model: f.model,
                driver: f.driver.map(str::to_owned),
                registered_device_id: f.registered_device_id,
            })
            .collect();
        Self {
            at_ms: scan.at_ms,
            account_id: scan.account_id,
            target: scan.target,
            found,
        }
    }
}
