//! How many orders are in each queue and at each step of it (028 US5): what the owner hears before a
//! step or a queue is taken out of use.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::order_replay::{At, QueuePart};
use super::order_states;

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

    /// One order in a queue.
    fn add(&mut self, part: &QueuePart) {
        let here = || part.things.iter().filter(|t| t.released.is_none());
        if here().next().is_none() {
            return;
        }
        *self.queues.entry(part.queue).or_default() += 1;
        let steps: HashSet<Uuid> = here()
            .filter_map(|thing| match thing.at {
                At::Step(id) => Some(id),
                At::Ready => None,
            })
            .collect();
        for step in steps {
            *self.steps.entry(step).or_default() += 1;
        }
    }
}

/// Those of `shop` now.
pub async fn of_shop(shop: Uuid) -> laravel::Result<QueueCounts> {
    let mut counts = QueueCounts::default();
    for order in order_states::in_queue(shop).await? {
        order.now.queues.iter().for_each(|part| counts.add(part));
    }
    Ok(counts)
}
