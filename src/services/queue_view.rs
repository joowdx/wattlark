//! The queue of a shop beside its machines: what each machine holds, and which of them started
//! again after their load (014 research R5, 017 research R4).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{ApplianceProfile, Cycle, Order, Running};
use crate::services::order_replay::{Run, RunState};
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
    /// Until when the run that was going before can still show.
    old_run_until_ms: Option<i64>,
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
        let quiet = ApplianceProfile::quiet_ms_in(shop).await?;
        let watched: Vec<_> = watched(&orders, &quiet).collect();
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

    pub fn old_run_until_ms(&self, order: Uuid, run: Run) -> Option<i64> {
        self.work.get(&(order, run))?.old_run_until_ms
    }

    /// The runs in `machine` now, with their orders. After it started again it holds none of them.
    pub fn in_machine(&self, machine: Uuid) -> impl Iterator<Item = (&OrderState, Run)> {
        self.last_in(machine)
            .filter(|(order, run)| !self.started_again(order.order.id, *run))
    }

    /// The orders in `machine` now, but `order`.
    pub fn others_in(&self, machine: Uuid, order: Uuid) -> Vec<&Order> {
        let held = self.in_machine(machine).map(|(other, _)| &other.order);
        let mut others: Vec<_> = held.filter(|other| other.id != order).collect();
        others.dedup_by_key(|other| other.id);
        others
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
    /// When it went in with the run that was going.
    in_it_ms: Option<i64>,
    stopped: Option<Stopped>,
}

/// The machine was said to have stopped when the run went in, or before that by whom it joined.
#[derive(Clone, Copy)]
struct Stopped {
    ms: i64,
    /// Until when a stopped machine can still look like running.
    quiet_by_ms: i64,
}

fn watched(orders: &[OrderState], quiet: &HashMap<Uuid, i64>) -> impl Iterator<Item = Watched> {
    let runs = orders
        .iter()
        .flat_map(|o| o.now.runs.iter().map(|run| (o.order.id, run)));
    runs.filter_map(move |(order, now)| {
        let machine = now.machine.filter(|_| now.state == RunState::In)?;
        let quiet_ms = quiet.get(&machine).copied().unwrap_or_default();
        let (since_ms, in_it_ms, stopped_ms) = match now.said {
            Some(said) if said.running == Running::InIt => {
                let stopped_ms = stopped_by(orders, machine, said.ms);
                // The run it went in with can turn out to have ended up to so long before.
                (said.ms - quiet_ms, Some(said.ms), stopped_ms)
            }
            // A move says it later than the run was put in.
            Some(said) => (now.watched_ms?.max(said.ms), None, Some(said.ms)),
            None => (now.watched_ms?, None, None),
        };
        Some(Watched {
            order,
            run: now.run,
            machine,
            since_ms,
            in_it_ms,
            stopped: stopped_ms.map(|ms| Stopped {
                ms,
                quiet_by_ms: ms + quiet_ms,
            }),
        })
    })
}

/// When `machine` was last said to have stopped, by `ms`.
fn stopped_by(orders: &[OrderState], machine: Uuid, ms: i64) -> Option<i64> {
    let runs = orders.iter().flat_map(|o| &o.now.runs);
    runs.filter(|now| now.machine == Some(machine))
        .filter_map(|now| now.said)
        .filter(|said| said.running == Running::Stopped && said.ms <= ms)
        .map(|said| said.ms)
        .max()
}

impl Watched {
    /// The first cycle that had not ended yet is the work on this run; another one is not.
    fn work(&self, cycles: &[Cycle]) -> Work {
        let own = |c: &&Cycle| c.machine_id == self.machine && self.owns(c);
        let own = cycles.iter().filter(own);
        let joined_ms = self.in_it_ms.and_then(|ms| {
            let started = own.clone().map(|c| c.started_ms);
            started.filter(|started_ms| *started_ms <= ms).max()
        });
        let later = own.filter(|c| joined_ms.is_none_or(|ms| c.started_ms >= ms));
        let first = later.clone().min_by_key(|c| c.started_ms);
        let old = first
            .filter(|c| c.ended_ms.is_none())
            .and_then(|c| self.old(c));
        Work {
            finished_ms: first.and_then(|c| c.ended_ms),
            again: later.count() > 1,
            old_run_until_ms: old.map(|stopped| stopped.quiet_by_ms),
        }
    }

    /// It had not ended yet. A cycle that was going when its machine was said to have stopped also
    /// has to go on for longer than a stopped machine looks like running.
    fn owns(&self, cycle: &Cycle) -> bool {
        let ended_by = |ms| cycle.ended_ms.is_some_and(|end| end <= ms);
        let old = self.old(cycle);
        !ended_by(self.since_ms) && !old.is_some_and(|stopped| ended_by(stopped.quiet_by_ms))
    }

    /// What was said, when `cycle` was going then.
    fn old(&self, cycle: &Cycle) -> Option<Stopped> {
        self.stopped.filter(|stopped| cycle.started_ms < stopped.ms)
    }
}
