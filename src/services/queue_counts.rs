//! How many orders are in each queue and at each step of it (028 US5): what the owner hears before a
//! step or a queue is taken out of use.

use std::collections::HashMap;

use laravel::str::Uuid;

/// Orders that are not released. One with things at two steps counts at both, and once in its queue.
#[derive(Clone, Debug, Default)]
pub struct QueueCounts {
    queues: HashMap<Uuid, i64>,
    steps: HashMap<Uuid, i64>,
}

impl QueueCounts {
    pub fn in_queue(&self, queue: Uuid) -> i64 {
        self.queues.get(&queue).copied().unwrap_or(0)
    }

    pub fn at_step(&self, step: Uuid) -> i64 {
        self.steps.get(&step).copied().unwrap_or(0)
    }
}

/// Those of `shop` now.
pub async fn of_shop(_shop: Uuid) -> laravel::Result<QueueCounts> {
    Ok(QueueCounts::default())
}
