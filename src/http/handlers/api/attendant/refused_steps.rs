//! What the refusal of a step says besides its reason (014 contracts/attendant-api.md, kind
//! `queue`), for the attendant to answer it at once.

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::actions::phone_records::{Marks, NewMarks, Reference, Work, order_named};
use crate::actions::queue_steps::NewStep;
use crate::http::resources::{AppOrder, AppReader};
use crate::models::{Order, OrderName, Phone, User};
use crate::services::order_replay::RunState;
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;

/// Which order an attended record marks, and the machines it puts loads in.
pub(super) struct Marked {
    order: Reference,
    machines: Vec<Uuid>,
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
        // Those whose other order nobody was asked about yet.
        let machine = |step: &NewStep| match step {
            NewStep::PutIn(into) | NewStep::Move(into) => {
                into.others.is_none().then_some(into.machine)
            }
            _ => None,
        };
        Some(Self {
            order: order.clone(),
            machines: steps.iter().filter_map(machine).collect(),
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
                if let Some((number, name)) = self.other(reader, &order).await? {
                    body["number"] = json!(number);
                    if let Some(name) = name {
                        body["name"] = json!(name);
                    }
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

    /// The order that is in one of the machines now, with the customer's name.
    async fn other(
        &self,
        reader: &AppReader<'_>,
        order: &Order,
    ) -> laravel::Result<Option<(i64, Option<String>)>> {
        let view = QueueView::of(reader.shop.id).await?;
        let held = self.machines.iter().flat_map(|m| view.in_machine(*m));
        let mut others = held.filter(|(other, _)| other.order.id != order.id);
        let Some((other, _)) = others.next() else {
            return Ok(None);
        };
        let name = OrderName::of([other.order.id]).await?;
        Ok(Some((other.order.number, name.into_values().next())))
    }
}

async fn state(order: &Order) -> laravel::Result<Option<OrderState>> {
    Ok(order_states::of(vec![order.clone()]).await?.pop())
}
