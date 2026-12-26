//! What the queue page says after a step was marked.

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Machine, MachineKind, Order, QueueEntry, QueueStep};

/// A step just marked, for the message with its `Undo`.
#[derive(Debug, Serialize)]
pub struct MarkedStep {
    pub order: Uuid,
    pub text: String,
    /// The entry an undo takes back; None after an undo.
    pub undoes: Option<Uuid>,
    pub released: bool,
}

impl MarkedStep {
    /// Says the last of `entries` that is about `order`.
    pub async fn of(order: &Order, entries: &[QueueEntry]) -> laravel::Result<Option<Self>> {
        let Some(last) = entries.last() else {
            return Ok(None);
        };
        let machine = match last.machine_id {
            Some(id) => Machine::find_or_fail(id).await?.name,
            None => String::new(),
        };
        let number = order.number;
        let run = match last.run_kind {
            Some(MachineKind::Dryer) => "dry",
            _ => "wash",
        };
        let text = match last.step {
            QueueStep::PutIn | QueueStep::Move => format!("{number} is in {machine}"),
            QueueStep::TakeOut => format!("{number} was taken out"),
            QueueStep::StillIn => format!("{number} is still in it"),
            QueueStep::NotDone => format!("The {run} of {number} was not done"),
            QueueStep::Packed => format!("{number} is ready"),
            QueueStep::Started => format!("{number} was started"),
            QueueStep::Finished => format!("The services of {number} are ready"),
            QueueStep::Released => format!("{number} was released"),
            QueueStep::Named => format!("The name of {number} was changed"),
            QueueStep::Undo => format!("The last step of {number} was taken back"),
        };
        Ok(Some(Self {
            order: order.id,
            text,
            undoes: (last.step != QueueStep::Undo).then_some(last.id),
            released: last.step == QueueStep::Released,
        }))
    }
}
