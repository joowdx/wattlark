//! Tells the devices of a shop that its queue changed (014 research R16): two numbers for each shop,
//! one that grows with every change and one with those of released orders, and a feed for whoever
//! listens now. Kept in memory. The numbers start from the server's start time, so after a restart
//! everyone reads once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use laravel::db;
use laravel::str::Uuid;
use tokio::sync::broadcast;

use crate::models::{Order, QueueEntry, QueueStep};

const FEED_CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueChange {
    pub shop: Uuid,
    pub revision: i64,
}

#[derive(Clone, Copy, Default)]
struct Counts {
    all: i64,
    released: i64,
}

#[derive(Clone)]
pub struct QueueNews {
    start_ms: i64,
    changes: Arc<Mutex<HashMap<Uuid, Counts>>>,
    feed: broadcast::Sender<QueueChange>,
}

impl QueueNews {
    pub fn new(start_ms: i64) -> Self {
        Self {
            start_ms,
            changes: Default::default(),
            feed: broadcast::channel(FEED_CAPACITY).0,
        }
    }

    pub fn revision(&self, shop: Uuid) -> i64 {
        self.start_ms + self.counts(shop).all
    }

    pub fn released_revision(&self, shop: Uuid) -> i64 {
        self.start_ms + self.counts(shop).released
    }

    /// The queue changed, not the released orders.
    pub fn tell(&self, shop: Uuid) {
        self.count(shop, false);
    }

    /// An order changed that is released, or was.
    pub fn tell_released(&self, shop: Uuid) {
        self.count(shop, true);
    }

    fn count(&self, shop: Uuid, released: bool) {
        // Sent under the lock so listeners see the numbers grow.
        let mut changes = self.lock();
        let count = changes.entry(shop).or_default();
        count.all += 1;
        count.released += i64::from(released);
        // A send fails only when nobody is listening.
        let _ = self.feed.send(QueueChange {
            shop,
            revision: self.start_ms + count.all,
        });
    }

    pub fn subscribe(&self) -> broadcast::Receiver<QueueChange> {
        self.feed.subscribe()
    }

    fn counts(&self, shop: Uuid) -> Counts {
        self.lock().get(&shop).copied().unwrap_or_default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, Counts>> {
        self.changes.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Tells that `order` changed once the save it is called in is committed; a failed save tells
/// nothing.
pub async fn after_save(order: &Order) -> laravel::Result<()> {
    let shop = order.shop_id;
    let released = QueueEntry::query()
        .filter(QueueEntry::order_id.eq(order.id))
        .filter(QueueEntry::step.eq(QueueStep::Released))
        .exists()
        .await?;
    db::after_commit(async move || {
        let news = laravel::resolve::<QueueNews>().await?;
        news.count(shop, released);
        Ok(())
    })
    .await
}

/// Tells that the queues of `shop` changed, or which services go to them, once that is committed.
pub async fn after_setup(shop: Uuid) -> laravel::Result<()> {
    db::after_commit(async move || {
        laravel::resolve::<QueueNews>().await?.tell(shop);
        Ok(())
    })
    .await
}

/// The same for a change of a sale, which may have no order.
pub async fn after_save_of_sale(sale: Uuid) -> laravel::Result<()> {
    match Order::with_sale(sale).await? {
        Some(order) => after_save(&order).await,
        None => Ok(()),
    }
}
