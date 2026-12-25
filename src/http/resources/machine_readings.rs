//! A machine's readings page (005, 008): the machine as on the status page, and the window's
//! chart points, gaps, totals, latest readings and cycles.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::cycles::CycleView;
use super::readings_window::{Asked, ReadingWindow, WindowLimits, WindowLinks};
use super::{ReadingResource, StatusMachine, StatusPage};
use crate::actions::machine_statuses::StoredCycles;
use crate::actions::meter_states::{MachineState, MeterState};
use crate::actions::reading_series::{self, ReadingSeries, WindowTotals};
use crate::models::{Cycle, Machine, Reading, Shop};
use crate::services::ChannelLive;
use crate::services::queue_view::QueueView;

#[derive(Debug, Serialize)]
pub struct MachineReadingsPage {
    pub machine: StatusMachine,
    pub window: ReadingWindow,
    pub limits: WindowLimits,
    pub links: WindowLinks,
    pub series: ReadingSeries,
    pub totals: WindowTotals,
    /// The newest readings in the window, newest first (FR-004).
    pub latest: Vec<ReadingResource>,
    pub server_now_ms: i64,
    pub threshold_ms: i64,
    /// Cycle bands for the chart: every cycle overlapping the padded span, open ones included.
    pub cycles_in_window: Vec<CycleView>,
}

/// How many readings the list shows.
const LATEST_ROWS: usize = 20;

impl MachineReadingsPage {
    /// The page for `asked`; the cycle history is loaded apart, only when the page asks for it.
    pub async fn load(
        shop: &Shop,
        machine: &Machine,
        live: &HashMap<Uuid, ChannelLive>,
        asked: Asked,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let status = StatusPage::load(shop, live, now_ms).await?;
        let shown = match status.machines.into_iter().find(|m| m.id == machine.id) {
            Some(m) => m,
            None => {
                let bare = MachineState {
                    machine: machine.clone(),
                    on: None,
                    state: MeterState::bare(0),
                };
                let cycles = StoredCycles::of(shop.id).await?;
                let queue = QueueView::of(shop.id).await?;
                let no_meter = HashMap::new();
                StatusMachine::new(shop, bare, &cycles, &queue, &no_meter, now_ms).await?
            }
        };
        let window = ReadingWindow::load(asked, shop.id, machine.id, now_ms).await?;
        let padded = window.padded();
        let readings =
            Reading::of_machine_between(shop.id, machine.id, padded.from_ms, padded.to_ms).await?;
        let (series, totals) =
            reading_series::build(&readings, window.span(), padded, status.threshold_ms);
        let latest = readings
            .iter()
            .rev()
            .filter(|r| (window.from_ms..window.to_ms).contains(&r.ts_ms))
            .take(LATEST_ROWS)
            .cloned()
            .map(ReadingResource::from)
            .collect();
        let cycles = Cycle::overlapping(machine.id, padded.from_ms, padded.to_ms).await?;
        let path = format!("/shops/{}/machines/{}/readings", shop.id, machine.id);
        Ok(Self {
            machine: shown,
            links: WindowLinks::new(&path, &window, &shop.time_zone)?,
            window,
            limits: WindowLimits::SERVER,
            series,
            totals,
            latest,
            server_now_ms: now_ms,
            threshold_ms: status.threshold_ms,
            cycles_in_window: CycleView::list(cycles).await?,
        })
    }
}
