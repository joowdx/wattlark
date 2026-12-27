//! What the queue page says after a step was marked.

use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::sale_photos::single_name;
use crate::models::{EntryThing, Machine, MachineKind, Order, QueueEntry, QueueStep, SoldItem};
use crate::services::order_states;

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
            QueueStep::Started | QueueStep::Finished => {
                let (what, are) = moved(order, last).await?;
                let to = last.step_name.as_deref().unwrap_or("Ready");
                match last.step {
                    QueueStep::Finished => format!("Order {number}: {what} {are} ready"),
                    _ => format!("Order {number}: {what} {are} in {to}"),
                }
            }
            QueueStep::Released if last.leaves_some => match only(order, last).await? {
                Some(name) => format!("Order {number}: {name} was released"),
                None => format!("Some of {number} was released"),
            },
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

/// What a mark of a queue moved, with its `is` or `are`.
async fn moved(order: &Order, mark: &QueueEntry) -> laravel::Result<(String, &'static str)> {
    if let Some(name) = only(order, mark).await? {
        return Ok((name, "is"));
    }
    let state = order_states::of(vec![order.clone()]).await?.pop();
    let state = state.or_abort(404)?;
    let moved = state.things_of(mark.id).len();
    let part = state.now.queues.iter();
    let part = part.filter(|p| Some(p.queue) == mark.queue_id);
    let all: usize = part.map(|p| p.things.len()).sum();
    Ok(match moved == all {
        true => (format!("all {all}"), "are"),
        false => (moved.to_string(), "are"),
    })
}

/// The name of the one single item that `mark` took; None when it took more, or a wash or a dry.
async fn only(order: &Order, mark: &QueueEntry) -> laravel::Result<Option<String>> {
    let things = EntryThing::of([mark.id]).await?.remove(&mark.id);
    let things = things.unwrap_or_default();
    let [thing] = things.as_slice() else {
        return Ok(None);
    };
    let bought = SoldItem::of_sales([order.sale_id]).await?;
    let bought = bought.get(&order.sale_id).map_or(&[][..], Vec::as_slice);
    let sold = (thing.sale_line_id, thing.sale_part_id);
    let mut items = bought.iter().filter(|i| i.taken_with.is_none());
    let item = items.find(|i| (Some(i.line_id), i.part_id) == sold);
    Ok(item
        .zip(thing.piece)
        .map(|(item, piece)| single_name(bought, item, piece)))
}
