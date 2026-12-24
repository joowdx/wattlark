//! Tells the devices of a shop that its queue changed (014 research R16): a number for each shop
//! that grows with every change, and a feed for whoever listens now. Kept in memory. The numbers
//! start from the server's start time, so after a restart everyone reads once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use laravel::db;
use laravel::str::Uuid;
use tokio::sync::broadcast;

const FEED_CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueChange {
    pub shop: Uuid,
    pub revision: i64,
}

#[derive(Clone)]
pub struct QueueNews {
    start_ms: i64,
    changes: Arc<Mutex<HashMap<Uuid, i64>>>,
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
        self.start_ms + self.lock().get(&shop).copied().unwrap_or_default()
    }

    pub fn tell(&self, shop: Uuid) {
        // Sent under the lock so listeners see the numbers grow.
        let mut changes = self.lock();
        let count = changes.entry(shop).or_default();
        *count += 1;
        // A send fails only when nobody is listening.
        let _ = self.feed.send(QueueChange {
            shop,
            revision: self.start_ms + *count,
        });
    }

    pub fn subscribe(&self) -> broadcast::Receiver<QueueChange> {
        self.feed.subscribe()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, i64>> {
        self.changes.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Tells the queue's news once the save it is called in is committed; a failed save tells nothing.
pub async fn after_save(shop: Uuid) -> laravel::Result<()> {
    db::after_commit(async move || {
        laravel::resolve::<QueueNews>().await?.tell(shop);
        Ok(())
    })
    .await
}
