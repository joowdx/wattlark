//! The sold washes and dries no machine has: still waiting when the period ended, or not done
//! (014 AS4-3, AS4-7).

use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::reconciliations::{Reconciliation, Waiting};
use crate::models::{MachineKind, User};

#[derive(Clone, Debug, Default, Serialize)]
pub struct SoldLoads {
    waiting: WaitingResource,
    not_done: Vec<NotDoneResource>,
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
struct WaitingResource {
    washes: i64,
    dries: i64,
}

#[derive(Clone, Debug, Serialize)]
struct NotDoneResource {
    order_id: Uuid,
    number: i64,
    kind: MachineKind,
    reason: String,
    attendant: String,
    ts_ms: i64,
}

impl SoldLoads {
    pub async fn new(r: &Reconciliation) -> laravel::Result<Self> {
        let Waiting { washes, dries } = r.waiting;
        let names = User::names(r.not_done.iter().map(|n| n.by)).await?;
        let not_done = r.not_done.iter().map(|n| NotDoneResource {
            order_id: n.order_id,
            number: n.number,
            kind: n.kind,
            reason: n.reason.clone(),
            attendant: names.get(&n.by).cloned().unwrap_or_default(),
            ts_ms: n.ts_ms,
        });
        Ok(Self {
            waiting: WaitingResource { washes, dries },
            not_done: not_done.collect(),
        })
    }
}
