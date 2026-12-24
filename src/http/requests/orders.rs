//! Steps on an order and its name (014 US2, US3; contracts/owner-web.md, contracts/attendant-api.md
//! kind `queue`; data-model.md `queue_entries.reason`, `order_names.name`).

use laravel::prelude::Enum;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::actions::Refusal;
use crate::actions::queue_steps::{Into, NewStep, NewSteps, Others};
use crate::models::{MachineKind, OrderPolicy, QueueStep};
use crate::services::order_replay::Run;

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
    others: Option<OthersInput>,
    undoes: Option<Uuid>,
}

#[laravel::input]
struct RunInput {
    #[validate(required)]
    kind: MachineKind,
    #[validate(required, min_value(1))]
    no: i64,
}

/// What was said about the order in the machine.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum OthersInput {
    TakenOut,
    Together,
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
    fn step(self) -> laravel::Result<NewStep> {
        let reason = self.reason.map(|r| r.trim().to_owned());
        let reason = reason.filter(|r| !r.is_empty());
        let run = self.run.map(|r| Run {
            kind: r.kind,
            no: r.no,
        });
        let run = run.ok_or_else(|| Refusal::invalid("run", "Say which wash or dry."));
        let machine = self.machine_id;
        let into = |run| {
            Ok::<_, laravel::Error>(Into {
                run,
                machine: machine
                    .ok_or_else(|| Refusal::invalid("machine_id", "Pick a machine."))?,
                others: self.others.map(Others::from),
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
            QueueStep::Released => NewStep::Released { reason },
            QueueStep::Undo => NewStep::Undo {
                undoes: self
                    .undoes
                    .ok_or_else(|| Refusal::invalid("undoes", "Say which step to take back."))?,
                reason,
            },
            QueueStep::Named => {
                return Err(Refusal::invalid("step", "A name is changed on its own."));
            }
        })
    }
}

impl From<OthersInput> for Others {
    fn from(others: OthersInput) -> Self {
        match others {
            OthersInput::TakenOut => Self::TakenOut,
            OthersInput::Together => Self::Together,
        }
    }
}
