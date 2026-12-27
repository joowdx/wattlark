//! What of an order is in a machine, for the app (014 contracts/attendant-api.md `GET /queue`).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::machine_statuses::{MachineStatus, StatusCode};
use crate::services::order_replay::{Run, RunNow, RunState};
use crate::services::order_states::OrderState;
use crate::services::queue_view::QueueView;

/// A run of the order in a machine, and what that machine does.
#[derive(Debug, Serialize)]
pub struct AppLoad {
    pub run: Run,
    pub id: Uuid,
    /// None when the meter does not say. Why it does not is never sent (010 AS8-11).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<LoadState>,
    pub since_ms: i64,
    /// It started again after its work on this order.
    pub again: bool,
    /// Until then `Running` may be the run that it was said to have stopped (017 FR-006).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_run_until_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadState {
    Running,
    Finished,
}

pub fn loads(
    state: &OrderState,
    view: &QueueView,
    status: &HashMap<Uuid, MachineStatus>,
) -> Vec<AppLoad> {
    let id = state.order.id;
    let runs = state.now.runs.iter().filter(|r| r.state == RunState::In);
    let load = |now: &RunNow| {
        let (machine, put_in) = (now.machine?, now.put_in?);
        let running = status
            .get(&machine)
            .filter(|s| s.code == StatusCode::Running);
        let finished_ms = view.finished_ms(id, now.run);
        let (state, since_ms) = match (running, finished_ms) {
            (Some(running), _) => (Some(LoadState::Running), running.since_ms),
            (None, Some(ms)) => (Some(LoadState::Finished), ms),
            (None, None) => (None, put_in.ms),
        };
        Some(AppLoad {
            run: now.run,
            id: machine,
            state,
            since_ms,
            again: view.started_again(id, now.run),
            old_run_until_ms: view.old_run_until_ms(id, now.run),
        })
    };
    runs.filter_map(load).collect()
}
