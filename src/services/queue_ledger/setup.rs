//! Queues, their steps and the order of the kinds ⇄ the entries of the shop that changed them (028
//! research R13). Each entry holds all of what it changed, as it is after the change, and as it `was`.

use std::collections::{BTreeMap, HashMap};

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{AuditEntry, ChainStatus, OwnQueue, OwnStep, Queue, Shop};
use crate::services::ledger::{broken, unrecorded};

pub fn queue_data(queue: &OwnQueue) -> Value {
    let mut data = json!({
        "id": queue.queue.id,
        "name": queue.queue.name,
        "place": queue.queue.place,
        "steps": queue.steps.iter().map(step_data).collect::<Vec<_>>(),
    });
    if queue.queue.removed_ms.is_some() {
        data["removed"] = json!(true);
    }
    data
}

fn step_data(step: &OwnStep) -> Value {
    let mut data = json!({ "id": step.id, "name": step.name, "place": step.place });
    if let Some(before) = step.before_id {
        data["removed"] = json!(true);
        data["before_id"] = json!(before);
    }
    data
}

/// The tabs in their order.
pub fn places_data<'a>(queues: impl Iterator<Item = &'a Queue>) -> Value {
    let place = |q: &Queue| json!({ "id": q.id, "name": q.name, "place": q.place });
    queues.map(place).collect()
}

/// Whether `queue` is as every shop starts with it. Nobody made that one, so no entry tells of it.
pub fn as_at_first(queue: &OwnQueue) -> bool {
    let shop = queue.queue.shop_id;
    let steps: Vec<_> = queue
        .steps
        .iter()
        .map(|s| (s.name.as_str(), s.place, s.id == shop, s.removed_ms))
        .collect();
    queue.queue.id == shop
        && queue.queue.name == "Services"
        && queue.queue.place == 1
        && queue.queue.removed_ms.is_none()
        && steps == [("To do", 0, false, None), ("In progress", 1, true, None)]
}

/// What an entry said last of something, and which entry.
type Said = (Uuid, Value);

/// The first queue or order of kinds that is not as the entries say; None when all agree.
pub(super) async fn check() -> laravel::Result<Option<ChainStatus>> {
    let entries = AuditEntry::query().get().await?;
    // Only the links say which came last: the clock can have been set back.
    let (chain, _) = AuditEntry::linked(&entries);
    let mut queues: BTreeMap<String, Said> = BTreeMap::new();
    let mut places: HashMap<String, Said> = HashMap::new();
    let mut kinds: HashMap<Uuid, Said> = HashMap::new();
    for entry in chain.into_iter().filter(|e| e.entity == "shop") {
        let data: Value = serde_json::from_str(&entry.data).unwrap_or(Value::Null);
        if let Some(id) = data["queue"]["id"].as_str() {
            places.remove(id);
            queues.insert(id.to_owned(), (entry.id, data["queue"].clone()));
        }
        for queue in data["queues"].as_array().into_iter().flatten() {
            if let Some(id) = queue["id"].as_str() {
                places.insert(id.to_owned(), (entry.id, queue["place"].clone()));
            }
        }
        if data["kinds"].is_array() {
            kinds.insert(entry.entity_id, (entry.id, data["kinds"].clone()));
        }
    }
    for shop in Shop::query().get().await? {
        for queue in OwnQueue::all_of(shop.id).await? {
            let id = queue.queue.id.to_string();
            let place = places.remove(&id);
            let now = queue_data(&queue);
            if let Some((entry, said)) = &place
                && now["place"] != *said
            {
                return Ok(Some(broken(*entry)));
            }
            match queues.remove(&id) {
                Some((entry, mut said)) => {
                    if let Some((_, place)) = place {
                        said["place"] = place;
                    }
                    if said != now {
                        return Ok(Some(broken(entry)));
                    }
                }
                None => {
                    // Only its place was changed, which is right by now.
                    let mut first = queue.clone();
                    first.queue.place = place.map_or(first.queue.place, |_| 1);
                    if !as_at_first(&first) {
                        return Ok(Some(unrecorded("queues", queue.queue.id)));
                    }
                }
            }
        }
        let now = shop.kind_order.as_ref().map(|_| json!(shop.kinds()));
        match (kinds.remove(&shop.id), now) {
            (Some((entry, said)), now) if now.as_ref() != Some(&said) => {
                return Ok(Some(broken(entry)));
            }
            (None, Some(_)) => return Ok(Some(unrecorded("shops", shop.id))),
            _ => {}
        }
    }
    let lost = queues.into_values().chain(places.into_values()).next();
    Ok(lost.map(|(entry, _)| broken(entry)))
}
