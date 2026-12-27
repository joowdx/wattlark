//! Which queue a service goes to (028 US2): what can be chosen, its place in the change history, and who
//! hears of it. `item_asks` has the rest of what an item asks for.

use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use super::item_asks::AskedChanges;
use crate::models::queue::followed_in;
use crate::models::{AskedFor, CatalogueItem, Queue};
use crate::services::queue_news;

/// Refuses what was `sent` when it names a queue that the shop does not have in use.
pub async fn check(shop: Uuid, sent: AskedChanges) -> laravel::Result<()> {
    let Some(queue) = sent.queue.flatten() else {
        return Ok(());
    };
    if Queue::of_shop(shop, queue)
        .await?
        .is_some_and(|q| q.removed_ms.is_none())
    {
        return Ok(());
    }
    Err(refused("queue_id"))
}

/// Refuses something sold for a queue that never was the shop's. It may have been removed since.
pub async fn check_sold(
    shop: Uuid,
    sold: impl IntoIterator<Item = AskedFor>,
    field: &'static str,
) -> laravel::Result<()> {
    let mut queues: Vec<Uuid> = sold.into_iter().filter_map(|asked| asked.queue).collect();
    queues.sort();
    queues.dedup();
    for queue in queues {
        if Queue::of_shop(shop, queue).await?.is_none() {
            return Err(refused(field));
        }
    }
    Ok(())
}

fn refused(field: &'static str) -> laravel::Error {
    Refusal::invalid(field, "Pick a queue of this shop.")
}

/// What `item` asks for when it is put back: it has no queue when that was removed meanwhile.
pub async fn put_back(item: &CatalogueItem, asked: AskedFor) -> laravel::Result<AskedFor> {
    let Some(queue) = followed_in(item.shop_id, asked.tracked, asked.queue) else {
        return Ok(asked);
    };
    let queue = Queue::of_shop(item.shop_id, queue).await?;
    Ok(if queue.is_some_and(|q| q.removed_ms.is_some()) {
        AskedFor {
            tracked: false,
            queue: None,
            ..asked
        }
    } else {
        asked
    })
}

/// Puts the change of the queue, with its name then, in the entry of the change to `item`.
pub async fn tell_change(
    item: &CatalogueItem,
    next: AskedFor,
    entry: &mut Map<String, Value>,
) -> laravel::Result<()> {
    let from = followed_in(item.shop_id, item.tracked, item.queue_id);
    let to = followed_in(item.shop_id, next.tracked, next.queue);
    if from == to || (item.queue_id.is_none() && next.queue.is_none()) {
        return Ok(());
    }
    entry.insert("queue_id".into(), json!({ "from": from, "to": to }));
    let names =
        json!({ "from": name(item.shop_id, from).await?, "to": name(item.shop_id, to).await? });
    entry.insert("queue".into(), names);
    Ok(())
}

async fn name(shop: Uuid, queue: Option<Uuid>) -> laravel::Result<Option<String>> {
    let Some(queue) = queue else { return Ok(None) };
    Ok(Queue::of_shop(shop, queue).await?.map(|q| q.name))
}

/// Tells the devices when `item` goes to another queue than it did as `was`, as that decides which
/// tabs there are.
pub async fn after_save(item: &CatalogueItem, was: Option<Uuid>) -> laravel::Result<()> {
    if item.queue_now() == was {
        return Ok(());
    }
    queue_news::after_setup(item.shop_id).await
}
