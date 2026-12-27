//! The services on the price list that go to each queue (028): it has a tab while it has one, and
//! cannot be taken out of use.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{CatalogueItem, Families};

/// A service, or the item that its variants are of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QueueService {
    pub id: Uuid,
    pub name: String,
}

/// Those of `shop` by queue, each item once, by name.
pub async fn of_shop(shop: Uuid) -> laravel::Result<HashMap<Uuid, Vec<QueueService>>> {
    let families = Families::of(shop).await?;
    let mut items = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .get()
        .await?;
    items.sort_by_cached_key(|item| families.place(item));
    let mut services: HashMap<Uuid, Vec<QueueService>> = HashMap::new();
    for item in items {
        let Some(queue) = item.queue_now() else {
            continue;
        };
        let (id, name) = families
            .family(&item)
            .map_or((item.id, &item.name), |family| {
                (family.item.id, &family.item.name)
            });
        let of_queue = services.entry(queue).or_default();
        if of_queue.iter().all(|service| service.id != id) {
            let name = name.clone();
            of_queue.push(QueueService { id, name });
        }
    }
    Ok(services)
}
