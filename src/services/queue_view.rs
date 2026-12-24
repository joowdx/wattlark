//! The queue of a shop beside its machines: what each machine holds, and which of them started
//! again after their load (014 research R5).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::Cycle;
use crate::services::order_replay::{Run, RunNow, RunState};
use crate::services::order_states::{self, OrderState};

pub struct QueueView {
    /// Those sold first at the front.
    pub orders: Vec<OrderState>,
    work: HashMap<(Uuid, Run), Work>,
}

/// What the machine that holds a run did since.
#[derive(Clone, Copy)]
struct Work {
    /// When its work on this run ended.
    finished_ms: Option<i64>,
    /// It started again after that.
    again: bool,
}

impl QueueView {
    /// `orders` that no machine holds.
    pub fn beside(orders: Vec<OrderState>) -> Self {
        let work = HashMap::new();
        Self { orders, work }
    }

    /// Read with a fixed number of queries.
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let orders = order_states::in_queue(shop).await?;
        let watched: Vec<_> = orders.iter().flat_map(watched).collect();
        let cycles = match watched.iter().map(|w| w.since_ms).min() {
            Some(oldest_ms) => Cycle::not_ended_by(shop, oldest_ms).await?,
            None => Vec::new(),
        };
        let work = watched.iter().map(|w| ((w.order, w.run), w.work(&cycles)));
        Ok(Self {
            work: work.collect(),
            orders,
        })
    }

    pub fn started_again(&self, order: Uuid, run: Run) -> bool {
        self.work.get(&(order, run)).is_some_and(|w| w.again)
    }

    pub fn finished_ms(&self, order: Uuid, run: Run) -> Option<i64> {
        self.work.get(&(order, run))?.finished_ms
    }

    /// The runs in `machine` now, with their orders. After it started again it holds none of them.
    pub fn in_machine(&self, machine: Uuid) -> impl Iterator<Item = (&OrderState, Run)> {
        self.last_in(machine)
            .filter(|(order, run)| !self.started_again(order.order.id, *run))
    }

    /// The runs nobody took out of `machine` yet, whether or not it started again.
    pub fn last_in(&self, machine: Uuid) -> impl Iterator<Item = (&OrderState, Run)> {
        self.orders
            .iter()
            .flat_map(|order| order.now.runs.iter().map(move |run| (order, run)))
            .filter(move |(_, now)| now.state == RunState::In && now.machine == Some(machine))
            .map(|(order, now)| (order, now.run))
    }
}

/// A run in a machine, and from when that machine's cycles matter to it.
struct Watched {
    order: Uuid,
    run: Run,
    machine: Uuid,
    since_ms: i64,
}

fn watched(order: &OrderState) -> impl Iterator<Item = Watched> {
    let id = order.order.id;
    let runs = order.now.runs.iter();
    runs.filter_map(move |now: &RunNow| {
        Some(Watched {
            order: id,
            run: now.run,
            machine: now.machine.filter(|_| now.state == RunState::In)?,
            since_ms: now.watched_ms?,
        })
    })
}

impl Watched {
    /// The first cycle that had not ended yet is the work on this run; another one is not.
    fn work(&self, cycles: &[Cycle]) -> Work {
        let later = cycles.iter().filter(|c| {
            c.machine_id == self.machine && c.ended_ms.is_none_or(|end| end > self.since_ms)
        });
        let first = later.clone().min_by_key(|c| c.started_ms);
        Work {
            finished_ms: first.and_then(|c| c.ended_ms),
            again: later.count() > 1,
        }
    }
}
