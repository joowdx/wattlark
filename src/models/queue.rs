//! The queues of the owner and their steps (028). Laundry, Ready and Released are not here: they are
//! the same in every shop. This is the one place that reads an empty `queue_id`.

use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::{QueueEntry, QueueStep, Shop, User};

/// A queue that services go to. The one a shop starts with has the shop's id, and is made with it by
/// the database. Taken out of use with `removed_ms`, never deleted.
#[model]
pub struct Queue {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    /// From 1, after Laundry.
    pub place: i64,
    pub created_ms: i64,
    pub removed_ms: Option<i64>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

/// A step of a queue before Ready. In progress of the queue a shop starts with has the shop's id.
#[model(table = "queue_steps")]
pub struct OwnStep {
    pub id: Uuid,
    pub queue_id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    /// 0 is the first step, which stays; from 1 the owner's own.
    pub place: i64,
    pub created_ms: i64,
    pub removed_ms: Option<i64>,
    /// The step that was before it when it was removed.
    pub before_id: Option<Uuid>,
}

/// A queue with its steps, the removed ones too, by place.
#[derive(Clone, Debug)]
pub struct OwnQueue {
    pub queue: Queue,
    pub steps: Vec<OwnStep>,
}

/// Which queue something goes to that was sold, or is on the price list, in `shop`; None when it is
/// not followed. From before 028 it has no queue: it is in the one the shop started with.
pub fn followed_in(shop: Uuid, tracked: bool, queue: Option<Uuid>) -> Option<Uuid> {
    tracked.then(|| queue.unwrap_or(shop))
}

impl Queue {
    /// Also one that was removed.
    pub async fn of_shop(shop: Uuid, id: Uuid) -> laravel::Result<Option<Self>> {
        let queue = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::id.eq(id));
        queue.first().await
    }
}

impl OwnQueue {
    /// All of `shop`, also those that were removed, in the order of the tabs.
    pub async fn all_of(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let queues = Queue::query()
            .filter(Queue::shop_id.eq(shop))
            .order_by(Queue::place)
            .order_by(Queue::created_ms);
        let steps = OwnStep::query()
            .filter(OwnStep::shop_id.eq(shop))
            .order_by(OwnStep::place)
            .order_by(OwnStep::created_ms);
        let steps = steps.get().await?;
        let with_steps = |queue: Queue| Self {
            steps: steps
                .iter()
                .filter(|s| s.queue_id == queue.id)
                .cloned()
                .collect(),
            queue,
        };
        Ok(queues.get().await?.into_iter().map(with_steps).collect())
    }

    /// One of `shop`, also when it was removed.
    pub async fn find(shop: Uuid, id: Uuid) -> laravel::Result<Self> {
        let queues = Self::all_of(shop).await?;
        queues.into_iter().find(|q| q.queue.id == id).or_abort(404)
    }

    /// Those of `shop` in use, in the order of the tabs.
    pub async fn in_use(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut queues = Self::all_of(shop).await?;
        queues.retain(|q| q.queue.removed_ms.is_none());
        Ok(queues)
    }

    /// The steps in use, the first one first.
    pub fn steps_now(&self) -> impl Iterator<Item = &OwnStep> {
        self.steps.iter().filter(|s| s.removed_ms.is_none())
    }

    pub fn first_step(&self) -> Option<&OwnStep> {
        self.steps.iter().find(|s| s.place == 0)
    }
}

/// From which step to which a mark `started` or `finished` goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Movement {
    pub queue: Uuid,
    pub from: Uuid,
    /// None is Ready.
    pub to: Option<Uuid>,
}

impl Movement {
    /// What `entry` does, with the queues of its shop; None for another mark. One from before 028
    /// goes from the first step to In progress, or from there to Ready, in the queue of the start.
    pub fn of(entry: &QueueEntry, queues: &[OwnQueue]) -> Option<Self> {
        if !matches!(entry.step, QueueStep::Started | QueueStep::Finished) {
            return None;
        }
        if let Some(queue) = entry.queue_id {
            let from = entry.from_step_id?;
            let to = entry.to_step_id;
            return Some(Self { queue, from, to });
        }
        let queue = entry.shop_id;
        let in_progress = entry.shop_id;
        let first = || queues.iter().find(|q| q.queue.id == queue)?.first_step();
        Some(if entry.step == QueueStep::Started {
            let (from, to) = (first()?.id, Some(in_progress));
            Self { queue, from, to }
        } else {
            let (from, to) = (in_progress, None);
            Self { queue, from, to }
        })
    }
}

#[factory(Queue)]
pub struct QueueFactory;

impl QueueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Queue> {
        create!(Queue {
            shop: Shop::factory(),
            name: format!("Queue {}", fake.unique().number(1..1_000_000)),
            place: 2,
            created_ms: crate::support::now_ms(),
        })
    }

    /// With its first step `To do` and `steps` after it.
    pub fn steps(self, steps: &[&str]) -> Self {
        let names: Vec<String> = [&["To do"], steps]
            .concat()
            .iter()
            .map(|&s| s.into())
            .collect();
        self.after_creating(move |queue| {
            let names = names.clone();
            async move {
                for (place, name) in (0..).zip(names) {
                    create!(OwnStep {
                        queue_id: queue.id,
                        shop_id: queue.shop_id,
                        name: name,
                        place: place,
                        created_ms: queue.created_ms,
                    })
                    .await?;
                }
                Ok(())
            }
        })
    }
}

/// The queues are the owner's to make and change.
pub struct QueuePolicy;

#[policy]
impl QueuePolicy {
    pub fn manage(user: &User) -> bool {
        user.is_owner()
    }
}
