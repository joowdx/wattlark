//! The queues of a shop with their steps, as the pages and the app get them (028
//! contracts/attendant-api.md "Queues").

use std::collections::BTreeMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{OwnQueue, OwnStep, Queue};
use crate::services::queue_services::{self, QueueService};
use crate::services::{queue_counts, queue_counts::QueueCounts};

#[derive(Clone, Debug, Serialize)]
pub struct QueueResource {
    pub id: Uuid,
    pub name: String,
    pub place: i64,
    /// The one the shop started with: what names no queue is in it.
    pub original: bool,
    /// Whether a service on the price list goes to it, so that it has a tab without an order too.
    pub has_services: bool,
    pub removed_ms: Option<i64>,
    pub steps: Vec<QueueStepResource>,
}

#[derive(Clone, Debug, Serialize)]
pub struct QueueStepResource {
    pub id: Uuid,
    pub name: String,
    pub place: i64,
    pub created_ms: i64,
    pub removed_ms: Option<i64>,
    pub before_id: Option<Uuid>,
}

impl From<OwnStep> for QueueStepResource {
    fn from(step: OwnStep) -> Self {
        Self {
            id: step.id,
            name: step.name,
            place: step.place,
            created_ms: step.created_ms,
            removed_ms: step.removed_ms,
            before_id: step.before_id,
        }
    }
}

impl QueueResource {
    fn new(queue: OwnQueue, has_services: bool) -> Self {
        let OwnQueue { queue, steps } = queue;
        Self {
            original: queue.id == queue.shop_id,
            id: queue.id,
            name: queue.name,
            place: queue.place,
            has_services,
            removed_ms: queue.removed_ms,
            steps: steps.into_iter().map(Into::into).collect(),
        }
    }

    /// All of `shop`, with the queues and steps that were removed, for the orders that name them.
    pub async fn all_of(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let services = queue_services::of_shop(shop).await?;
        let queues = OwnQueue::all_of(shop).await?.into_iter();
        let queues = queues.map(|q| {
            let has_services = services.contains_key(&q.queue.id);
            Self::new(q, has_services)
        });
        Ok(queues.collect())
    }
}

/// A queue in use on the page Queues, with what keeps it from being removed.
#[derive(Debug, Serialize)]
pub struct SetupQueue {
    #[serde(flatten)]
    pub queue: QueueResource,
    pub services: Vec<QueueService>,
    /// How many orders are in it and not released, and how many at each step.
    pub orders: i64,
    pub step_orders: BTreeMap<Uuid, i64>,
}

impl SetupQueue {
    pub async fn of_shop(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut services = queue_services::of_shop(shop).await?;
        let counts = queue_counts::of_shop(shop).await?;
        let queues = OwnQueue::in_use(shop).await?.into_iter();
        let queues = queues.map(|queue| {
            let services = services.remove(&queue.queue.id).unwrap_or_default();
            Self::new(queue, services, &counts)
        });
        Ok(queues.collect())
    }

    fn new(mut queue: OwnQueue, services: Vec<QueueService>, counts: &QueueCounts) -> Self {
        queue.steps.retain(|step| step.removed_ms.is_none());
        let at_step = |step: &OwnStep| (step.id, counts.at_step(step.id));
        Self {
            orders: counts.in_queue(queue.queue.id),
            step_orders: queue.steps.iter().map(at_step).collect(),
            queue: QueueResource::new(queue, !services.is_empty()),
            services,
        }
    }
}

/// A queue in use that a service can go to, for the form of an item.
#[derive(Debug, Serialize)]
pub struct QueueChoice {
    pub id: Uuid,
    pub name: String,
}

impl From<Queue> for QueueChoice {
    fn from(queue: Queue) -> Self {
        Self {
            id: queue.id,
            name: queue.name,
        }
    }
}

impl QueueChoice {
    pub async fn of_shop(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let queues = OwnQueue::in_use(shop).await?.into_iter();
        Ok(queues.map(|q| q.queue.into()).collect())
    }
}
