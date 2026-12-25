//! What the refusal of a step says besides its reason (014 contracts/attendant-api.md, kind
//! `queue`), for the attendant to answer it at once.

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::actions::machine_statuses;
use crate::actions::phone_records::{Marks, NewMarks, Reference, Work, order_named};
use crate::actions::queue_steps::{Into, NewStep};
use crate::http::resources::{AppOrder, AppReader};
use crate::models::{Machine, Order, OrderName, Phone, User};
use crate::services::order_replay::RunState;
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;

/// Which order an attended record marks, and what it said about the machines it puts loads in.
pub(super) struct Marked {
    order: Reference,
    loads: Vec<Into>,
}

impl Marked {
    pub(super) fn by(work: Option<&Work>) -> Option<Self> {
        let Some(Work::Queue(NewMarks { order, marks, .. })) = work else {
            return None;
        };
        let steps = match marks {
            Marks::Steps(steps) => steps.as_slice(),
            Marks::Undo { .. } | Marks::Named(_) => &[],
        };
        let load = |step: &NewStep| match step {
            NewStep::PutIn(into) | NewStep::Move(into) => Some(into.clone()),
            _ => None,
        };
        Some(Self {
            order: order.clone(),
            loads: steps.iter().filter_map(load).collect(),
        })
    }

    /// Adds to the `body` of a refusal what is on the server now.
    pub(super) async fn explain(
        &self,
        phone: &Phone,
        reader: &AppReader<'_>,
        body: &mut Value,
    ) -> laravel::Result<()> {
        let code = body["code"].as_str().unwrap_or_default().to_owned();
        if code == "not_found" {
            return Ok(());
        }
        let order = order_named(phone, &self.order).await?;
        match code.as_str() {
            "order_changed" | "step_not_possible" => {
                body["order"] = json!(AppOrder::one(reader, &order).await?);
            }
            "machine_taken" => {
                // Those whose other order nobody was asked about yet.
                let unasked = self.loads.iter().filter(|load| load.others.is_none());
                let machines: Vec<Uuid> = unasked.map(|load| load.machine).collect();
                name_other(reader, &order, &machines, body).await?;
            }
            "machine_running" => {
                if let Some(machine) = self.running(reader).await? {
                    name_other(reader, &order, &[machine], body).await?;
                }
            }
            "not_paid" => {
                body["owed_minor"] = json!(state(&order).await?.and_then(|s| s.owed_minor))
            }
            "runs_open" | "reason_needed" => {
                let state = state(&order).await?;
                let runs = state.iter().flat_map(|s| &s.now.runs);
                // Packing takes out what is in a machine; only a run nobody marked stops it.
                let open = runs.filter(|r| match r.state {
                    RunState::Waiting => true,
                    RunState::In => code == "reason_needed",
                    RunState::Out | RunState::NotDone => false,
                });
                body["runs"] = open.map(|r| json!(r.run)).collect();
            }
            "already_released" => {
                let state = state(&order).await?;
                if let Some(release) = state.as_ref().and_then(OrderState::release) {
                    let by = User::names([release.user_id])
                        .await?
                        .remove(&release.user_id);
                    body["released"] = json!({ "ts_ms": release.ts_ms, "by": by });
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The first machine that runs and that nothing was said about.
    async fn running(&self, reader: &AppReader<'_>) -> laravel::Result<Option<Uuid>> {
        for load in self.loads.iter().filter(|load| load.running.is_none()) {
            let machine = Machine::find_or_fail(load.machine).await?;
            if machine_statuses::is_running(&machine, reader.live, reader.now_ms).await? {
                return Ok(Some(machine.id));
            }
        }
        Ok(None)
    }
}

/// Adds the number and the customer's name of another order that is in one of `machines` now.
async fn name_other(
    reader: &AppReader<'_>,
    order: &Order,
    machines: &[Uuid],
    body: &mut Value,
) -> laravel::Result<()> {
    let view = QueueView::of(reader.shop.id).await?;
    let held = machines.iter().flat_map(|m| view.in_machine(*m));
    let mut others = held.filter(|(other, _)| other.order.id != order.id);
    let Some((other, _)) = others.next() else {
        return Ok(());
    };
    body["number"] = json!(other.order.number);
    let name = OrderName::of([other.order.id]).await?;
    if let Some(name) = name.into_values().next() {
        body["name"] = json!(name);
    }
    Ok(())
}

async fn state(order: &Order) -> laravel::Result<Option<OrderState>> {
    Ok(order_states::of(vec![order.clone()]).await?.pop())
}
