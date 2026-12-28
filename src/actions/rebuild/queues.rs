//! The queues and the order of the kinds in the first entries of the new change history (028).

use laravel::str::Uuid;
use serde_json::json;

use super::first_entries::carried;
use crate::models::{AuditEntity, OwnQueue, Shop};
use crate::services::queue_ledger::{as_at_first, queue_data};

/// Those of `shop` that are not as every shop starts with them.
pub(super) async fn entries(owner: Uuid, shop: &Shop) -> laravel::Result<()> {
    let queues = OwnQueue::all_of(shop.id).await?;
    let queues = queues.iter().filter(|queue| !as_at_first(queue));
    let queues = queues.map(|queue| json!({ "queue": queue_data(queue) }));
    let kinds = shop.kind_order.as_ref();
    let kinds = kinds.map(|_| json!({ "kinds": shop.kinds() }));
    let networks = shop.meter_networks.as_ref();
    let networks = networks.map(|_| json!({ "networks": shop.networks() }));
    for data in queues.chain(kinds).chain(networks) {
        carried(owner, Some(shop.id), AuditEntity::Shop, shop.id, data).await?;
    }
    Ok(())
}
