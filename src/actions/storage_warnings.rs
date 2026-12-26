//! The low-storage warning (001 FR-031): one open `storage_low` event per shop while free space
//! is low.

use laravel::model::create;

use crate::models::{Event, EventKind};
use crate::support::transaction;

/// Opens a `storage_low` event for every shop without an open one; returns how many it opened.
pub async fn raise(now_ms: i64, detail: &str) -> laravel::Result<usize> {
    transaction::write(async || {
        let shops = Event::shops_without_open(EventKind::StorageLow).await?;
        for shop_id in &shops {
            create!(Event {
                channel_id: None,
                shop_id: *shop_id,
                meter_id: None,
                machine_id: None,
                kind: EventKind::StorageLow,
                cause: None,
                started_ms: now_ms,
                ended_ms: None,
                detail: detail.to_owned(),
                actor_user_id: None,
            })
            .await?;
        }
        Ok(shops.len())
    })
    .await
}

/// Closes every open `storage_low` event; returns how many it closed.
pub async fn clear(now_ms: i64) -> laravel::Result<u64> {
    Event::close_open_of_kind(EventKind::StorageLow, now_ms).await
}
