//! The rows of the Meters page, and of the meters a scan found (005 AS1-6 to AS1-9).

use laravel::str::Uuid;
use serde::Serialize;

use super::{MachineResource, MeterResource, StatusState, labels};
use crate::actions::meter_scans::ScannedMeter;
use crate::actions::meter_states::ShopMeters;

/// A registered meter on the Meters page: the meter, where it answers now and its state.
#[derive(Debug, Serialize)]
pub struct MeterRow {
    #[serde(flatten)]
    pub meter: MeterResource,
    pub ip: Option<String>,
    pub state: StatusState,
    /// The state in words, by the gap cause's side (009 US5).
    pub word: &'static str,
}

impl MeterRow {
    /// In the order of `machines`, the meters on none of them last.
    pub fn all(shop: ShopMeters, machines: &[MachineResource]) -> Vec<Self> {
        let mut rows: Vec<Self> = shop
            .meters
            .into_iter()
            .map(|(p, s)| {
                let channels = shop.channels.get(&p.id).map_or(&[][..], Vec::as_slice);
                Self {
                    meter: MeterResource::new(p, channels, &shop.fitted),
                    ip: s.ip,
                    word: labels::meter_state(s.state, s.gap_cause),
                    state: s.state,
                }
            })
            .collect();
        rows.sort_by_key(|row| {
            let on = |m: &MachineResource| Some(m.id) == row.meter.machine_id;
            machines.iter().position(on).unwrap_or(machines.len())
        });
        rows
    }
}

/// What a scan found, flashed once to the Meters page (019 data-model "Scan result").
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

impl From<ScannedMeter> for FoundRow {
    fn from(meter: ScannedMeter) -> Self {
        Self {
            mac: meter.mac,
            ip: meter.ip,
            model: meter.model,
            driver: meter.driver,
            registered: meter.registered_meter_id.is_some(),
        }
    }
}
