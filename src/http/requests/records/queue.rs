//! Steps on an order (014 US2, US3; contracts/attendant-api.md kind `queue`).

use laravel::str::Uuid;
use serde_json::Value;

use super::{NamedInput, checked};
use crate::actions::Refusal;
use crate::actions::phone_records::{Marks, NewMarks, Work};
use crate::http::requests::order_things::{self, ThingInput};
use crate::http::requests::orders::{self, StepInput};

#[laravel::input]
#[validate(anyone)]
pub(super) struct QueueData {
    order: NamedInput,
    after: Option<Uuid>,
    #[validate(required.message("Say which step."), max_items(50))]
    steps: Vec<Value>,
}

/// A tablet can take back a step whose id it does not know yet.
#[laravel::input]
#[validate(anyone)]
struct UndoData {
    undoes: NamedInput,
    #[validate(max_length(200).message("Keep the reason to 200 characters."))]
    reason: Option<String>,
    #[validate(max_items(2000))]
    things: Option<Vec<ThingInput>>,
}

impl QueueData {
    pub(super) async fn work(self, key: &str) -> laravel::Result<Work> {
        Ok(Work::Queue(NewMarks {
            submit_key: key.to_owned(),
            order: self.order.reference()?,
            after: self.after,
            marks: marks(self.steps).await?,
        }))
    }
}

/// A name and an undo stand alone in their record.
async fn marks(steps: Vec<Value>) -> laravel::Result<Marks> {
    if let [only] = steps.as_slice() {
        match only["step"].as_str() {
            Some("named") => return Ok(Marks::Named(None)),
            Some("undo") => {
                let undo: UndoData = checked(only.clone()).await?;
                return Ok(Marks::Undo {
                    undoes: undo.undoes.reference()?,
                    reason: orders::written(undo.reason),
                    things: order_things::named(undo.things)?,
                });
            }
            _ => {}
        }
    }
    if steps.is_empty() || steps.iter().any(|step| step["step"] == "undo") {
        return Err(Refusal::invalid("steps", "These steps do not go together."));
    }
    let mut read = Vec::with_capacity(steps.len());
    for step in steps {
        read.push(checked::<StepInput>(step).await?.step()?);
    }
    Ok(Marks::Steps(read))
}
