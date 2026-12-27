//! Steps on an order and its name (014 US2, US3; contracts/owner-web.md, contracts/attendant-api.md
//! kind `queue`; data-model.md `queue_entries.reason`, `sale_names.name`).

use laravel::str::Uuid;

use super::days::Refused;
use super::order_things::{self, ThingInput};
use super::people;
use crate::actions::Refusal;
use crate::actions::queue_steps::{Into, Moving, NewStep, NewSteps};
use crate::models::{MachineKind, OrderPolicy, Others, QueueStep, Running, Shop, User};
use crate::services::order_replay::Run;
use crate::support::shop_time;

#[laravel::input]
#[validate(authorize(OrderPolicy::work, route("order")))]
pub struct StoreSteps {
    #[validate(required, min_length(16), max_length(64))]
    pub submit_key: String,
    /// The last entry shown for the order.
    pub after: Option<Uuid>,
    #[validate(required, max_items(50))]
    pub steps: Vec<StepInput>,
}

#[laravel::input]
pub struct StepInput {
    #[validate(required)]
    step: QueueStep,
    run: Option<RunInput>,
    machine_id: Option<Uuid>,
    #[validate(max_length(200).message("Keep the reason to 200 characters."))]
    reason: Option<String>,
    others: Option<Others>,
    running: Option<Running>,
    undoes: Option<Uuid>,
    queue_id: Option<Uuid>,
    from_step_id: Option<Uuid>,
    to_step_id: Option<Uuid>,
    #[validate(max_items(2000))]
    things: Option<Vec<ThingInput>>,
}

#[laravel::input]
struct RunInput {
    #[validate(required)]
    kind: MachineKind,
    #[validate(required, min_value(1))]
    no: i64,
}

/// No name, or an empty one, takes the name away.
#[laravel::input]
#[validate(authorize(OrderPolicy::work, route("order")))]
pub struct UpdateOrderName {
    #[validate(required, min_length(16), max_length(64))]
    pub submit_key: String,
    #[validate(max_length(200))]
    pub name: Option<String>,
}

impl StoreSteps {
    pub fn steps(self) -> laravel::Result<NewSteps> {
        let alone = |s: &StepInput| s.step == QueueStep::Undo;
        if self.steps.is_empty() || (self.steps.len() > 1 && self.steps.iter().any(alone)) {
            return Err(Refusal::invalid("steps", "These steps do not go together."));
        }
        let steps = self.steps.into_iter().map(StepInput::step);
        Ok(NewSteps {
            submit_key: self.submit_key,
            after: self.after,
            steps: steps.collect::<laravel::Result<_>>()?,
        })
    }
}

impl StepInput {
    pub(super) fn step(self) -> laravel::Result<NewStep> {
        let loads = matches!(self.step, QueueStep::PutIn | QueueStep::Move);
        if self.running.is_some() && !loads {
            let message = "Only a wash or dry that is put in a machine says whether it runs.";
            return Err(Refusal::invalid("running", message));
        }
        let reason = written(self.reason);
        let run = self.run.map(|r| Run {
            kind: r.kind,
            no: r.no,
        });
        let run = run.ok_or_else(|| Refusal::invalid("run", "Say which wash or dry."));
        let machine = self.machine_id;
        let things = order_things::named(self.things)?;
        let moving = |to: Option<Uuid>, things| Moving {
            queue: self.queue_id,
            from: self.from_step_id,
            to,
            things,
        };
        let into = |run| {
            Ok::<_, laravel::Error>(Into {
                run,
                machine: machine
                    .ok_or_else(|| Refusal::invalid("machine_id", "Pick a machine."))?,
                others: self.others,
                running: self.running,
            })
        };
        Ok(match self.step {
            QueueStep::PutIn => NewStep::PutIn(into(run?)?),
            QueueStep::Move => NewStep::Move(into(run?)?),
            QueueStep::TakeOut => NewStep::TakeOut(run?),
            QueueStep::StillIn => NewStep::StillIn(run?),
            QueueStep::NotDone => NewStep::NotDone {
                run: run?,
                reason: reason
                    .ok_or_else(|| Refusal::invalid("reason", "Say why it was not done."))?,
            },
            QueueStep::Packed => NewStep::Packed,
            QueueStep::Started => NewStep::Started(moving(self.to_step_id, things)),
            QueueStep::Finished => NewStep::Finished(moving(None, things)),
            QueueStep::Released => NewStep::Released { reason, things },
            QueueStep::Undo => NewStep::Undo {
                undoes: self
                    .undoes
                    .ok_or_else(|| Refusal::invalid("undoes", "Say which step to take back."))?,
                reason,
                things,
            },
            QueueStep::Named => {
                return Err(Refusal::invalid("step", "A name is changed on its own."));
            }
        })
    }
}

/// The reason without the space around it; None when nothing is left.
pub(super) fn written(reason: Option<String>) -> Option<String> {
    let reason = reason.map(|r| r.trim().to_owned());
    reason.filter(|r| !r.is_empty())
}

/// The released orders asked for, kept as typed so the form shows what the address says.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct ReleasedFilter {
    pub day: Option<String>,
    pub released_by: Option<String>,
}

/// One of the shop's days, and one person or everybody.
pub struct Released {
    pub from_ms: i64,
    pub to_ms: i64,
    pub by: Option<Uuid>,
}

impl ReleasedFilter {
    /// Without a day, the shop's today.
    pub fn or_today(self, now_ms: i64, zone: &str) -> laravel::Result<Self> {
        let today = shop_time::local_text(now_ms, zone)?[..10].to_owned();
        let day = self.day.filter(|day| !day.trim().is_empty());
        Ok(Self {
            day: Some(day.unwrap_or(today)),
            ..self
        })
    }

    /// What to list, or each refused field's reason.
    pub fn asked(
        &self,
        shop: &Shop,
        workers: &[User],
    ) -> laravel::Result<Result<Released, Refused>> {
        let day = self
            .day
            .as_deref()
            .and_then(|day| shop_time::date(day.trim()));
        let by = people::chosen(self.released_by.as_deref(), workers);
        let (Some(day), Some(by)) = (day, by) else {
            let mut refused = Refused::new();
            if day.is_none() {
                refused.insert("day".to_owned(), "Enter a date as YYYY-MM-DD.".to_owned());
            }
            if by.is_none() {
                refused.insert("released_by".to_owned(), people::REFUSED.to_owned());
            }
            return Ok(Err(refused));
        };
        Ok(Ok(Released {
            from_ms: shop_time::local_midnight_ms(day, &shop.time_zone)?,
            to_ms: shop_time::local_midnight_ms(day.tomorrow()?, &shop.time_zone)?,
            by,
        }))
    }
}
