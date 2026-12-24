//! Marking steps on an order (014 US2, US3; research R6, R7): one save of steps, all or none. The
//! replay decides whether a step fits, the same way it does when the order is read.

use laravel::db;
use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::queue_entries::{self, Details, Submission};
use super::{Made, Refusal};
use crate::models::{Machine, MachineKind, Order, QueueEntry, QueueStep, User};
use crate::services::order_replay::{NoEffect, OrderNow, Outcome, Run, Stage};
use crate::services::order_states::{self, OrderState};
use crate::services::queue_news;
use crate::services::queue_view::QueueView;
use crate::support::transaction;

/// What was said about the order that is in the machine already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Others {
    TakenOut,
    Together,
}

/// A machine for a run, and the answer about the order in it.
#[derive(Clone, Debug)]
pub struct Into {
    pub run: Run,
    pub machine: Uuid,
    pub others: Option<Others>,
}

#[derive(Clone, Debug)]
pub enum NewStep {
    PutIn(Into),
    Move(Into),
    TakeOut(Run),
    StillIn(Run),
    NotDone {
        run: Run,
        reason: String,
    },
    Packed,
    Released {
        reason: Option<String>,
    },
    Undo {
        undoes: Uuid,
        reason: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub struct NewSteps {
    pub submit_key: String,
    /// The last entry the device showed for the order.
    pub after: Option<Uuid>,
    pub steps: Vec<NewStep>,
}

/// Saves `new` on `order` and returns its entries; the same key again returns the stored ones.
pub async fn mark(
    actor: &User,
    order: &Order,
    new: NewSteps,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Vec<QueueEntry>> {
    let known = stored(order, &new.submit_key).await?;
    if !known.is_empty() {
        return Ok(known);
    }
    let marked = transaction::write(async || {
        let by = Submission {
            user: actor.id,
            key: &new.submit_key,
            phone,
            made,
        };
        let entries = Marking::of(order, by, new.after).await?.all(&new).await?;
        queue_news::after_save(order.shop_id).await?;
        Ok(entries)
    })
    .await;
    match marked {
        // The same key won a race with this request: answer with what it stored.
        Err(error) if db::is_unique_violation(&error) => {
            let known = stored(order, &new.submit_key).await?;
            if known.is_empty() {
                Err(error)
            } else {
                Ok(known)
            }
        }
        other => other,
    }
}

async fn stored(order: &Order, key: &str) -> laravel::Result<Vec<QueueEntry>> {
    QueueEntry::query()
        .filter(QueueEntry::order_id.eq(order.id))
        .filter(QueueEntry::submit_key.eq(key.to_owned()))
        .order_by(QueueEntry::position.asc())
        .get()
        .await
}

/// The order while the steps of one save are added to it.
struct Marking<'a> {
    by: Submission<'a>,
    order: OrderState,
    now: OrderNow,
    added: Vec<QueueEntry>,
    position: i64,
}

impl<'a> Marking<'a> {
    async fn of(order: &Order, by: Submission<'a>, after: Option<Uuid>) -> laravel::Result<Self> {
        let state = order_states::of(vec![order.clone()]).await?.pop();
        let order = state.or_abort(404)?;
        if order.entries.last().map(|e| e.id) != after {
            return Err(moved_on(&order.now));
        }
        Ok(Self {
            by,
            now: order.now.clone(),
            order,
            added: Vec::new(),
            position: 0,
        })
    }

    async fn all(mut self, new: &NewSteps) -> laravel::Result<Vec<QueueEntry>> {
        if self.order.left_ms().is_some() && self.now.stage != Stage::Released {
            return Err(does_not_fit());
        }
        for step in &new.steps {
            self.one(step).await?;
        }
        Ok(self.added)
    }

    async fn one(&mut self, step: &NewStep) -> laravel::Result<()> {
        let of = |run: &Run| Details {
            run: Some(*run),
            ..Details::default()
        };
        let (step, details) = match step {
            NewStep::PutIn(into) => (QueueStep::PutIn, self.load(into).await?),
            NewStep::Move(into) => (QueueStep::Move, self.load(into).await?),
            NewStep::TakeOut(run) => (QueueStep::TakeOut, of(run)),
            NewStep::StillIn(run) => (QueueStep::StillIn, of(run)),
            NewStep::NotDone { run, reason } => {
                let reason = Some(reason.clone());
                (QueueStep::NotDone, Details { reason, ..of(run) })
            }
            NewStep::Packed => (QueueStep::Packed, Details::default()),
            NewStep::Released { reason } => (QueueStep::Released, self.release(reason)?),
            NewStep::Undo { undoes, reason } => (QueueStep::Undo, self.undo(*undoes, reason)?),
        };
        self.add(step, details).await
    }

    async fn add(&mut self, step: QueueStep, details: Details) -> laravel::Result<()> {
        self.position += 1;
        let order = &self.order.order;
        let entry = queue_entries::store(order, step, details, &self.by, self.position).await?;
        let id = entry.id;
        self.added.push(entry);
        self.now = self.order.with(&self.added);
        match self.now.outcome(id) {
            Some(Outcome::Stands) => Ok(()),
            Some(Outcome::NoEffect(NoEffect::RunsWaiting)) => Err(Refusal::error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "runs_open",
                None,
                "Say which machine each wash and dry was in, or that it was not done.",
            )),
            Some(Outcome::NoEffect(NoEffect::Released)) => Err(moved_on(&self.now)),
            _ => Err(does_not_fit()),
        }
    }

    /// Checks the machine, and takes out the order in it when that is what was said (R6).
    async fn load(&mut self, into: &Into) -> laravel::Result<Details> {
        let machine = usable(self.order.order.shop_id, into).await?;
        let view = QueueView::of(machine.shop_id).await?;
        let others: Vec<_> = view
            .in_machine(machine.id)
            .filter(|(other, _)| other.order.id != self.order.order.id)
            .collect();
        match (others.first(), into.others) {
            (Some((other, _)), None) => {
                let message = format!("Order {} is in {}.", other.order.number, machine.name);
                return Err(Refusal::conflict("machine_taken", "machine_id", message));
            }
            (_, Some(Others::TakenOut)) => {
                for (other, run) in others {
                    let details = Details {
                        run: Some(run),
                        ..Details::default()
                    };
                    self.position += 1;
                    let (step, at) = (QueueStep::TakeOut, self.position);
                    queue_entries::store(&other.order, step, details, &self.by, at).await?;
                }
            }
            _ => {}
        }
        Ok(Details {
            run: Some(into.run),
            machine: Some(machine.id),
            ..Details::default()
        })
    }

    /// Clothes that are not ready are given back only with a reason.
    fn release(&self, reason: &Option<String>) -> laravel::Result<Details> {
        if self.now.stage < Stage::Ready && reason.is_none() {
            return Err(Refusal::error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "reason_needed",
                Some("reason"),
                "This order is not ready. Say why it is released now.",
            ));
        }
        Ok(Details {
            reason: reason.clone(),
            ..Details::default()
        })
    }

    fn undo(&self, undoes: Uuid, reason: &Option<String>) -> laravel::Result<Details> {
        if self.now.stage == Stage::Released && reason.is_none() {
            return Err(Refusal::invalid("reason", "Say why it is not released."));
        }
        Ok(Details {
            undoes: Some(undoes),
            reason: reason.clone(),
            ..Details::default()
        })
    }
}

/// The active machine of the shop that takes the run.
async fn usable(shop: Uuid, into: &Into) -> laravel::Result<Machine> {
    let refused = |message: String| Refusal::invalid("machine_id", message);
    let machine = Machine::query()
        .filter(Machine::id.eq(into.machine))
        .filter(Machine::shop_id.eq(shop))
        .first()
        .await?
        .ok_or_else(|| refused("Pick a machine of this shop.".to_owned()))?;
    if machine.kind != into.run.kind {
        let kind = match into.run.kind {
            MachineKind::Washer => "washer",
            MachineKind::Dryer => "dryer",
        };
        return Err(refused(format!("Pick a {kind}.")));
    }
    if !machine.active {
        return Err(refused(format!("{} is not used any more.", machine.name)));
    }
    Ok(machine)
}

/// Somebody else marked a step on it since the device last read the queue.
fn moved_on(now: &OrderNow) -> laravel::Error {
    let (code, message) = match now.stage {
        Stage::Released => ("already_released", "This order was already released."),
        _ => ("order_changed", "This order was just changed."),
    };
    Refusal::error(StatusCode::CONFLICT, code, None, message)
}

fn does_not_fit() -> laravel::Error {
    Refusal::error(
        StatusCode::UNPROCESSABLE_ENTITY,
        "step_not_possible",
        None,
        "This step does not fit the order any more.",
    )
}
