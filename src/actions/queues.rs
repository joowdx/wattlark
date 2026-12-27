//! The owner's queues and their steps (028 US1). Each change is saved whole, with one entry of the
//! shop that holds the queue as it is after it. What was taken out of use is kept for the orders that
//! name it.

use std::collections::HashSet;

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Value, json};

use super::Refusal;
use super::queue_names::{self, NewStepName};
use crate::models::package_part::listed;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, OwnQueue, OwnStep, Queue, Shop,
};
use crate::services::queue_ledger::{places_data, queue_data};
use crate::services::{queue_counts, queue_news, queue_services};
use crate::support::{now_ms, transaction};

/// So that a mistake cannot fill the tabs.
const MOST: usize = 20;

/// A queue as the owner's form has it.
#[derive(Clone, Debug)]
pub struct QueueForm {
    pub name: String,
    /// Those before Ready; the first one is the first step.
    pub steps: Vec<NewStepName>,
}

/// A step that goes, with the number of orders in it that the owner was told of.
#[derive(Clone, Copy, Debug)]
pub struct GoneStep {
    pub id: Uuid,
    pub orders: i64,
}

pub async fn add(actor: Uuid, shop: &Shop, form: &QueueForm) -> laravel::Result<Queue> {
    transaction::write(async || {
        let there = OwnQueue::in_use(shop.id).await?;
        if there.len() >= MOST {
            let message = format!("A shop can have up to {MOST} queues.");
            return Err(Refusal::lacking("invalid", "name", message));
        }
        let name = queue_names::of_queue(&form.name, &there, None)?;
        let steps = queue_names::of_steps(&form.steps)?;
        let last = there.iter().map(|q| q.queue.place).max();
        let queue = create!(Queue {
            shop_id: shop.id,
            name,
            place: last.unwrap_or(0) + 1,
            created_ms: now_ms(),
        })
        .await?;
        for (place, name) in (0..).zip(steps) {
            add_step(&queue, name, place).await?;
        }
        let now = OwnQueue::find(shop.id, queue.id).await?;
        record(actor, shop.id, json!({ "queue": queue_data(&now) })).await?;
        Ok(queue)
    })
    .await
}

/// Saves `queue` as in `form`, without the steps in `gone`. The page was made at `revision`.
pub async fn change(
    actor: Uuid,
    queue: &Queue,
    form: &QueueForm,
    gone: &[GoneStep],
    revision: i64,
) -> laravel::Result<()> {
    let shop = queue.shop_id;
    transaction::write(async || {
        let there = OwnQueue::in_use(shop).await?;
        let was = there.iter().find(|q| q.queue.id == queue.id);
        let was = was.ok_or_else(changed_meanwhile)?;
        if Shop::setup_revision(shop).await? != revision {
            return Err(changed_meanwhile());
        }
        let name = queue_names::of_queue(&form.name, &there, Some(queue.id))?;
        let steps = queue_names::of_steps(&form.steps)?;
        check_steps(was, form, gone)?;
        refuse_miscounted(was, gone).await?;
        if name != was.queue.name {
            update!(Queue::query().filter(Queue::id.eq(queue.id)) { name }).await?;
        }
        for ((place, sent), name) in (0..).zip(&form.steps).zip(steps) {
            let Some(id) = sent.id else {
                add_step(queue, name, place).await?;
                continue;
            };
            update!(OwnStep::query().filter(OwnStep::id.eq(id)) { name, place }).await?;
        }
        take_out(was, gone).await?;
        let (was, now) = (queue_data(was), OwnQueue::find(shop, queue.id).await?);
        let now = queue_data(&now);
        if was == now {
            return Ok(());
        }
        record(actor, shop, json!({ "queue": now, "was": was })).await
    })
    .await
}

/// Takes `queue` out of use, when nothing needs it.
pub async fn remove(actor: Uuid, queue: &Queue) -> laravel::Result<()> {
    let shop = queue.shop_id;
    transaction::write(async || {
        let was = OwnQueue::find(shop, queue.id).await?;
        if was.queue.removed_ms.is_some() {
            return Ok(());
        }
        let services = queue_services::of_shop(shop).await?.remove(&queue.id);
        let services = services.unwrap_or_default();
        let names: Vec<&str> = services.iter().map(|s| s.name.as_str()).collect();
        let orders = queue_counts::of_shop(shop).await?.in_queue(queue.id);
        if let Some(why) = needed_by(&names, orders) {
            return Err(Refusal::conflict("queue_needed", "queue", why));
        }
        update!(Queue::query().filter(Queue::id.eq(queue.id)) {
            removed_ms: Some(now_ms()),
        })
        .await?;
        let now = OwnQueue::find(shop, queue.id).await?;
        let data = json!({ "queue": queue_data(&now), "was": queue_data(&was) });
        record(actor, shop, data).await
    })
    .await
}

/// Puts the queues of `shop` in the order of `ids`, which has all in use.
pub async fn order(actor: Uuid, shop: &Shop, ids: &[Uuid]) -> laravel::Result<()> {
    transaction::write(async || {
        let there = OwnQueue::in_use(shop.id).await?;
        let sent: HashSet<Uuid> = ids.iter().copied().collect();
        let same = sent.len() == ids.len() && ids.len() == there.len();
        if !same || !there.iter().all(|q| sent.contains(&q.queue.id)) {
            return Err(changed_meanwhile());
        }
        if there.iter().map(|q| &q.queue.id).eq(ids) {
            return Ok(());
        }
        for (place, id) in (1..).zip(ids) {
            update!(Queue::query().filter(Queue::id.eq(*id)) { place }).await?;
        }
        let now = OwnQueue::in_use(shop.id).await?;
        let queues = places_data(now.iter().map(|q| &q.queue));
        record(actor, shop.id, json!({ "queues": queues })).await
    })
    .await
}

/// Writes what the owner changed in how `shop` works, and tells the devices.
pub(super) async fn record(actor: Uuid, shop: Uuid, data: Value) -> laravel::Result<()> {
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(shop),
        entity: AuditEntity::Shop,
        entity_id: shop,
        action: AuditAction::Update,
        data,
    })
    .await?;
    queue_news::after_setup(shop).await
}

async fn add_step(queue: &Queue, name: String, place: i64) -> laravel::Result<()> {
    create!(OwnStep {
        queue_id: queue.id,
        shop_id: queue.shop_id,
        name,
        place,
        created_ms: now_ms(),
    })
    .await?;
    Ok(())
}

/// Every step in use is either in the form, the first one first, or gone.
fn check_steps(was: &OwnQueue, form: &QueueForm, gone: &[GoneStep]) -> laravel::Result<()> {
    let refused = |message: &str| Err(Refusal::lacking("invalid", "steps", message));
    let first = was.first_step().map(|step| step.id);
    if form.steps.first().and_then(|step| step.id) != first {
        return refused("The first step stays first.");
    }
    let sent = form.steps.iter().filter_map(|step| step.id);
    let mut sent: Vec<Uuid> = sent.chain(gone.iter().map(|step| step.id)).collect();
    let mut there: Vec<Uuid> = was.steps_now().map(|step| step.id).collect();
    sent.sort();
    there.sort();
    if sent != there {
        return refused("These are not the steps of this queue.");
    }
    Ok(())
}

/// Refuses when other orders are in a step by now than the owner was told of.
async fn refuse_miscounted(was: &OwnQueue, gone: &[GoneStep]) -> laravel::Result<()> {
    if gone.is_empty() {
        return Ok(());
    }
    let counts = queue_counts::of_shop(was.queue.shop_id).await?;
    for (i, step) in gone.iter().enumerate() {
        let now = counts.at_step(step.id);
        if now != step.orders {
            let name = was.steps.iter().find(|s| s.id == step.id);
            let name = name.map_or("", |s| &s.name);
            let message = format!("{} in {name} now.", orders_are(now));
            let field = format!("removed.{i}.orders");
            return Err(Refusal::conflict("orders_moved", field, message));
        }
    }
    Ok(())
}

/// What is at a step that is `gone` goes back to the last one before it that stays.
async fn take_out(was: &OwnQueue, gone: &[GoneStep]) -> laravel::Result<()> {
    let goes = |step: &OwnStep| gone.iter().any(|g| g.id == step.id);
    let mut before = None;
    for step in was.steps_now() {
        if !goes(step) {
            before = Some(step.id);
            continue;
        }
        update!(OwnStep::query().filter(OwnStep::id.eq(step.id)) {
            removed_ms: Some(now_ms()),
            before_id: before,
        })
        .await?;
    }
    Ok(())
}

/// `Shoe Cleaning goes to it, and 2 orders are in it.`; None when nothing needs the queue.
fn needed_by(services: &[&str], orders: i64) -> Option<String> {
    let go = if services.len() == 1 { "goes" } else { "go" };
    let go = format!("{} {go} to it", listed(services, "and"));
    let are = format!("{} in it", orders_are(orders));
    match (services.is_empty(), orders) {
        (true, 0) => None,
        (true, _) => Some(format!("{are}.")),
        (false, 0) => Some(format!("{go}.")),
        (false, _) => Some(format!("{go}, and {are}.")),
    }
}

fn orders_are(orders: i64) -> String {
    match orders {
        0 => "No order is".to_owned(),
        1 => "1 order is".to_owned(),
        many => format!("{many} orders are"),
    }
}

fn changed_meanwhile() -> laravel::Error {
    let message = "The queues were changed meanwhile. Here they are as they are now.";
    Refusal::conflict("setup_changed", "revision", message)
}
