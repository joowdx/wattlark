//! Marking steps on an order (014 US2, US3; research R6, R7): one save of steps, all or none. The
//! replay decides whether a step fits, the same way it does when the order is read.

mod checks;
mod loading;

use laravel::db;
use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::queue_entries::{self, Details, Submission};
use super::{Made, Refusal};
use crate::models::{Order, Others, QueueEntry, QueueStep, Running, User};
use crate::services::order_replay::{NoEffect, OrderNow, Outcome, Run, Stage};
use crate::services::order_states::{self, OrderState};
use crate::services::queue_news;
use crate::support::transaction;

/// A machine for a run, and the answers about the order in it and about the machine when it runs.
#[derive(Clone, Debug)]
pub struct Into {
    pub run: Run,
    pub machine: Uuid,
    pub others: Option<Others>,
    pub running: Option<Running>,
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
    Started,
    Finished,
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
    /// The last entry the device showed for the order; not looked at when the steps waited.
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
        let marking = Marking::of(actor, order, by).await?;
        let last = marking.order.entries.last().map(|e| e.id);
        if !made.waited() && last != new.after {
            return Err(checks::moved_on(&marking.now));
        }
        let entries = marking.all(&new.steps).await?;
        queue_news::after_save(order).await?;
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

/// Gives the clothes of `order` to the customer in the transaction of the payment for them.
pub(super) async fn release(
    actor: &User,
    order: &Order,
    by: Submission<'_>,
) -> laravel::Result<()> {
    let marking = Marking::of(actor, order, by).await?;
    marking.all(&[NewStep::Released { reason: None }]).await?;
    Ok(())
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
    by_owner: bool,
    order: OrderState,
    now: OrderNow,
    added: Vec<QueueEntry>,
    position: i64,
    /// The save says that the order is packed, so its machines are those of the past.
    packs: bool,
}

impl<'a> Marking<'a> {
    async fn of(actor: &User, order: &Order, by: Submission<'a>) -> laravel::Result<Self> {
        let state = order_states::of(vec![order.clone()]).await?.pop();
        let order = state.or_abort(404)?;
        Ok(Self {
            by,
            by_owner: actor.is_owner(),
            now: order.now.clone(),
            order,
            added: Vec::new(),
            position: 0,
            packs: false,
        })
    }

    async fn all(mut self, steps: &[NewStep]) -> laravel::Result<Vec<QueueEntry>> {
        let left = self.order.left_ms().is_some() && self.now.stage != Stage::Released;
        if left && !self.waited() {
            return Err(checks::does_not_fit());
        }
        self.packs = steps.iter().any(|step| matches!(step, NewStep::Packed));
        for step in steps {
            self.one(step).await?;
        }
        Ok(self.added)
    }

    /// The steps were made without the server. What happened is kept, also when it changes nothing
    /// any more (research R7).
    fn waited(&self) -> bool {
        self.by.made.waited()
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
            NewStep::Started => (QueueStep::Started, self.serves()?),
            NewStep::Finished => (QueueStep::Finished, self.serves()?),
            NewStep::Released { reason } => (QueueStep::Released, self.released(reason)?),
            NewStep::Undo { undoes, reason } => (QueueStep::Undo, self.undone(*undoes, reason)?),
        };
        self.add(step, details).await
    }

    async fn add(&mut self, step: QueueStep, details: Details) -> laravel::Result<()> {
        if details.run.is_some_and(|run| self.now.run(run).is_none()) {
            return Err(checks::does_not_fit());
        }
        self.position += 1;
        let order = &self.order.order;
        let entry = queue_entries::store(order, step, details, &self.by, self.position).await?;
        let id = entry.id;
        self.added.push(entry);
        self.now = self.order.with(&self.added);
        match self.now.outcome(id) {
            Some(Outcome::Stands) => Ok(()),
            _ if self.waited() => Ok(()),
            Some(Outcome::NoEffect(NoEffect::RunsWaiting)) => Err(Refusal::error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "runs_open",
                None,
                "Say which machine each wash and dry was in, or that it was not done.",
            )),
            Some(Outcome::NoEffect(NoEffect::Released)) => Err(checks::moved_on(&self.now)),
            _ => Err(checks::does_not_fit()),
        }
    }
}
