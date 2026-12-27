//! What the refusal of a step, of a changed photo or of an addition says besides its reason (014
//! contracts/attendant-api.md, kind `queue`, and 021, kind `photos`), for the attendant to answer it at
//! once.

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::actions::machine_statuses;
use crate::actions::phone_records::{Marks, NewMarks, Reference, Work, order_named};
use crate::actions::queue_steps::{Into, NamedThing, NewStep};
use crate::http::resources::{AppOrder, AppReader};
use crate::models::{Machine, Order, Phone, SaleName, User};
use crate::services::order_replay::{Run, RunState};
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;

/// Which order an attended record is about, and what it said about the machines it puts loads in.
pub(super) struct Marked {
    order: Reference,
    loads: Vec<Into>,
    /// What it releases, when it does not release everything (028).
    releases: Option<Vec<NamedThing>>,
}

impl Marked {
    pub(super) fn by(work: Option<&Work>) -> Option<Self> {
        let (order, steps) = match work? {
            Work::Queue(NewMarks { order, marks, .. }) => match marks {
                Marks::Steps(steps) => (order, steps.as_slice()),
                Marks::Undo { .. } | Marks::Named(_) => (order, [].as_slice()),
            },
            Work::Photos { order, .. } | Work::Addition { order, .. } => (order, [].as_slice()),
            Work::Payment { order, payment, .. } if payment.release => (order, [].as_slice()),
            _ => return None,
        };
        let releases = match work? {
            Work::Payment { payment, .. } => payment.things.clone(),
            _ => steps.iter().find_map(|step| match step {
                NewStep::Released { things, .. } => things.clone(),
                _ => None,
            }),
        };
        let load = |step: &NewStep| match step {
            NewStep::PutIn(into) | NewStep::Move(into) => Some(into.clone()),
            _ => None,
        };
        Some(Self {
            order: order.clone(),
            loads: steps.iter().filter_map(load).collect(),
            releases,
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
            "order_changed" | "step_not_possible" | "photos_locked" | "photo_changed"
            | "photos_full" | "photo_needed" | "released" | "voided" => {
                body["order"] = json!(AppOrder::one(reader, &order).await?);
            }
            "machine_taken" => {
                // Those whose other order nobody was asked about yet.
                let unasked = self.loads.iter().filter(|load| load.others.is_none());
                let machines: Vec<Uuid> = unasked.map(|load| load.machine).collect();
                name_others(reader, &order, &machines, body).await?;
            }
            "machine_running" => {
                if let Some(machine) = self.running(reader).await? {
                    name_others(reader, &order, &[machine], body).await?;
                }
            }
            "not_paid" => {
                body["owed_minor"] = json!(state(&order).await?.and_then(|s| s.owed_minor))
            }
            "runs_open" | "reason_needed" => {
                let state = state(&order).await?;
                let runs = state.iter().flat_map(|s| &s.now.runs);
                let runs = runs.filter(|r| r.released.is_none() && self.is_about(r.run));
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
                let last = |s: &OrderState| s.entry(s.now.releases.last()?.entry).cloned();
                if let Some(release) = state.as_ref().and_then(last) {
                    let by = User::names([release.user_id])
                        .await?
                        .remove(&release.user_id);
                    body["released"] = json!({ "ts_ms": release.ts_ms, "by": by });
                }
                body["order"] = json!(AppOrder::one(reader, &order).await?);
            }
            _ => {}
        }
        Ok(())
    }

    fn is_about(&self, run: Run) -> bool {
        let named = self.releases.as_ref();
        named.is_none_or(|things| things.contains(&NamedThing::Run(run)))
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

/// Adds the other orders in the first of `machines` that holds any, for the question to name each:
/// its answer is about all of them.
async fn name_others(
    reader: &AppReader<'_>,
    order: &Order,
    machines: &[Uuid],
    body: &mut Value,
) -> laravel::Result<()> {
    let view = QueueView::of(reader.shop.id).await?;
    let held = machines.iter().map(|m| view.others_in(*m, order.id));
    let others = held.into_iter().find(|others| !others.is_empty());
    let others = others.unwrap_or_default();
    let names = SaleName::of(others.iter().map(|other| other.sale_id)).await?;
    let other = |other: &&Order| match names.get(&other.sale_id) {
        Some(name) => json!({ "number": other.number, "name": name }),
        None => json!({ "number": other.number }),
    };
    body["others"] = others.iter().map(other).collect();
    Ok(())
}

async fn state(order: &Order) -> laravel::Result<Option<OrderState>> {
    Ok(order_states::of(vec![order.clone()]).await?.pop())
}
