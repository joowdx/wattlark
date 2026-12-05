//! A machine's readings page: the machine as on the status page, its last hour of readings with
//! the cycles in it, and its cycle history by shop-local day.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use laravel::time::civil::Date;

use super::cycles::{CycleHistory, CycleView};
use super::{ReadingResource, StatusMachine, StatusPage};
use crate::models::{Cycle, Machine, Reading, Shop};
use crate::services::PlugLive;

/// How much the page shows: an hour of one-second readings.
pub const READINGS_WINDOW_MS: i64 = 3_600_000;

/// `[from_ms, to_ms)`. It ends now, unless the machine has recorded nothing in it; then it is the
/// last hour the machine recorded, and `ends_now` is false.
#[derive(Debug, Serialize)]
pub struct ReadingsWindow {
    pub from_ms: i64,
    pub to_ms: i64,
    pub ends_now: bool,
}

#[derive(Debug, Serialize)]
pub struct MachineReadingsPage {
    pub machine: StatusMachine,
    pub readings: Vec<ReadingResource>,
    pub window: ReadingsWindow,
    pub server_now_ms: i64,
    pub threshold_ms: i64,
    /// Cycle bands for the chart.
    pub cycles_in_window: Vec<CycleView>,
    pub history: CycleHistory,
}

impl MachineReadingsPage {
    pub async fn load(
        shop: &Shop,
        machine: &Machine,
        live: &HashMap<Uuid, PlugLive>,
        before: Option<Date>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let status = StatusPage::load(shop, live, now_ms).await?;
        let shown = match status.machines.into_iter().find(|m| m.id == machine.id) {
            Some(m) => m,
            None => {
                let named = (machine.id, machine.name.clone(), machine.kind);
                StatusMachine::new(shop, named, None, now_ms).await?
            }
        };
        let latest = Reading::latest_of_machine(shop.id, machine.id).await?;
        let to_ms = match latest {
            Some(r) if r.ts_ms < now_ms - READINGS_WINDOW_MS => r.ts_ms + 1,
            _ => now_ms,
        };
        let from_ms = to_ms - READINGS_WINDOW_MS;
        let readings = Reading::of_machine_between(shop.id, machine.id, from_ms, to_ms)
            .await?
            .into_iter()
            .map(ReadingResource::from)
            .collect();
        let cycles_in_window =
            CycleView::list(Cycle::overlapping(machine.id, from_ms, to_ms).await?).await?;
        let history = CycleHistory::load(shop, machine.id, before, now_ms).await?;
        Ok(Self {
            machine: shown,
            readings,
            window: ReadingsWindow {
                from_ms,
                to_ms,
                ends_now: to_ms == now_ms,
            },
            server_now_ms: now_ms,
            threshold_ms: status.threshold_ms,
            cycles_in_window,
            history,
        })
    }
}
