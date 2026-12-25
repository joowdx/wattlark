//! The rows of the Plugs page, and of the plugs a scan found (005 AS1-6 to AS1-9).

use laravel::str::Uuid;
use serde::Serialize;

use super::{PlugResource, StatusState, labels};
use crate::actions::plug_scans::ScannedPlug;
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

/// What a scan found, flashed once to the Plugs page (019 data-model "Scan result").
#[derive(Debug, Serialize)]
pub struct ScanResult {
    pub at_ms: i64,
    pub account_id: Uuid,
    /// The one address scanned; none is the whole network.
    pub target: Option<String>,
    pub found: Vec<FoundRow>,
}

#[derive(Debug, Serialize)]
pub struct FoundRow {
    pub mac: String,
    pub ip: String,
    pub model: String,
    /// None: this type is not supported.
    pub driver: Option<&'static str>,
    /// In any shop, when it was found.
    pub registered: bool,
}

impl From<ScannedPlug> for FoundRow {
    fn from(plug: ScannedPlug) -> Self {
        Self {
            mac: plug.mac,
            ip: plug.ip,
            model: plug.model,
            driver: plug.driver,
            registered: plug.registered_device_id.is_some(),
        }
    }
}
