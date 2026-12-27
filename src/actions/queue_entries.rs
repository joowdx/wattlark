//! One row for each step on an order, written with its entry in the permanent history.

use laravel::model::create;
use laravel::str::Uuid;

use super::Made;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, EntryThing, NewAuditEntry, Order, Others, QueueEntry,
    QueueStep, Running,
};
use crate::services::order_replay::{Run, Thing};
use crate::services::order_states::Marked;
use crate::services::queue_ledger;

/// Who marks steps, when, and under which key; the steps of one save share it.
pub(super) struct Submission<'a> {
    pub user: Uuid,
    pub key: &'a str,
    pub phone: Option<Uuid>,
    pub made: &'a Made,
}

#[derive(Default)]
pub(super) struct Details {
    pub run: Option<Run>,
    pub machine: Option<Uuid>,
    pub running: Option<Running>,
    pub others: Option<Others>,
    pub reason: Option<String>,
    pub undoes: Option<Uuid>,
    pub queue: Option<Uuid>,
    pub from: Option<Uuid>,
    pub to: Option<Uuid>,
    pub step_name: Option<String>,
    pub leaves_some: bool,
    pub things: Vec<Thing>,
}

pub(super) async fn store(
    order: &Order,
    step: QueueStep,
    details: Details,
    by: &Submission<'_>,
    position: i64,
) -> laravel::Result<Marked> {
    let entry = create!(QueueEntry {
        shop_id: order.shop_id,
        order_id: order.id,
        step,
        run_kind: details.run.map(|r| r.kind),
        run_no: details.run.map(|r| r.no),
        machine_id: details.machine,
        running: details.running,
        others: details.others,
        reason: details.reason,
        undoes_id: details.undoes,
        queue_id: details.queue,
        from_step_id: details.from,
        to_step_id: details.to,
        step_name: details.step_name,
        leaves_some: details.leaves_some,
        user_id: by.user,
        ts_ms: by.made.ms,
        arrived_ms: by.made.arrived_ms,
        time_certain: by.made.certain,
        phone_id: by.phone,
        submit_key: by.key.to_owned(),
        position,
    })
    .await?;
    let things = keep(&entry, &details.things).await?;
    let mut data = queue_ledger::entry_data(&entry, &things);
    by.made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(by.made.actor(by.user)),
        shop: Some(order.shop_id),
        entity: AuditEntity::QueueEntry,
        entity_id: entry.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    Ok(Marked { entry, things })
}

async fn keep(entry: &QueueEntry, things: &[Thing]) -> laravel::Result<Vec<EntryThing>> {
    let mut kept = Vec::with_capacity(things.len());
    for (no, thing) in (1..).zip(things) {
        let (run, piece) = match thing {
            Thing::Run(run) => (Some(run), None),
            Thing::Piece(piece) => (None, Some(piece)),
        };
        let thing = create!(EntryThing {
            entry_id: entry.id,
            no,
            shop_id: entry.shop_id,
            run_kind: run.map(|r| r.kind),
            run_no: run.map(|r| r.no),
            sale_line_id: piece.map(|p| p.line),
            sale_part_id: piece.and_then(|p| p.part),
            piece: piece.map(|p| p.no),
        });
        kept.push(thing.await?);
    }
    Ok(kept)
}
