//! The queues of a shop and the order of its kinds, as the owner's pages send them (028
//! contracts/owner-web.md "Routes"). The action says what is wrong with a name, beside its field.

use laravel::str::Uuid;

use crate::actions::queue_names::NewStepName;
use crate::actions::queues::{GoneStep, QueueForm};
use crate::models::{ItemKind, QueuePolicy};

#[laravel::input]
#[validate(authorize(QueuePolicy::manage))]
pub struct StoreQueue {
    pub name: Option<String>,
    #[validate(max_items(50))]
    pub steps: Option<Vec<StepNameInput>>,
}

#[laravel::input]
#[validate(authorize(QueuePolicy::manage))]
pub struct UpdateQueue {
    pub name: Option<String>,
    #[validate(max_items(50))]
    pub steps: Option<Vec<StepNameInput>>,
    #[validate(max_items(50))]
    pub removed: Option<Vec<GoneStepInput>>,
    #[validate(required)]
    pub revision: i64,
}

#[laravel::input]
pub struct StepNameInput {
    id: Option<Uuid>,
    /// None while it is empty in the form.
    name: Option<String>,
}

#[laravel::input]
pub struct GoneStepInput {
    #[validate(required)]
    id: Uuid,
    #[validate(required, min_value(0))]
    orders: i64,
}

#[laravel::input]
#[validate(authorize(QueuePolicy::manage))]
pub struct UpdateQueueOrder {
    #[validate(present, max_items(100))]
    pub queues: Vec<Uuid>,
}

#[laravel::input]
#[validate(authorize(QueuePolicy::manage))]
pub struct UpdateKindOrder {
    #[validate(present, max_items(100))]
    pub kinds: Vec<ItemKind>,
}

impl StoreQueue {
    pub fn form(self) -> QueueForm {
        form(self.name, self.steps)
    }
}

impl UpdateQueue {
    pub fn parts(self) -> (QueueForm, Vec<GoneStep>, i64) {
        let gone = self.removed.into_iter().flatten().map(|step| GoneStep {
            id: step.id,
            orders: step.orders,
        });
        let gone = gone.collect();
        (form(self.name, self.steps), gone, self.revision)
    }
}

fn form(name: Option<String>, steps: Option<Vec<StepNameInput>>) -> QueueForm {
    let steps = steps.into_iter().flatten().map(|step| NewStepName {
        id: step.id,
        name: step.name.unwrap_or_default(),
    });
    QueueForm {
        name: name.unwrap_or_default(),
        steps: steps.collect(),
    }
}
