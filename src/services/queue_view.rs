//! The queue of a shop beside its machines: what each machine holds, and which of them started
//! again after their load (014 research R5, 017 research R4).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{ApplianceProfile, Cycle, Order, Running};
use crate::services::order_replay::{Run, RunState, Said, WentIn};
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
        let (cycles, said) = match watched.iter().map(|w| w.since_ms).min() {
            Some(oldest_ms) => (
                Cycle::not_ended_by(shop, oldest_ms).await?,
                // What was said before that no longer counts for a cycle that ended after it.
                said(shop, oldest_ms - longest(&quiet), &orders).await?,
            ),
            None => Default::default(),
        };
        let work = watched
            .iter()
            .map(|w| ((w.order, w.run), w.work(&cycles, &said)));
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
    /// How long that machine still looks like running after it stopped.
    quiet_ms: i64,
    since_ms: i64,
    went_in: WentIn,
}

/// What was said since `from_ms` of the machines of `shop` that ran, also by orders that have left.
async fn said(shop: Uuid, from_ms: i64, queue: &[OrderState]) -> laravel::Result<Vec<Said>> {
    let left = order_states::that_said(shop, from_ms, queue).await?;
    let orders = queue.iter().chain(&left);
    let mut said: Vec<Said> = orders.flat_map(|o| o.now.said.iter().copied()).collect();
    said.sort_by_key(|s| s.ms);
    Ok(said)
}

fn watched(orders: &[OrderState], quiet: &HashMap<Uuid, i64>) -> impl Iterator<Item = Watched> {
    let runs = orders
        .iter()
        .flat_map(|o| o.now.runs.iter().map(|run| (o.order.id, run)));
    runs.filter_map(|(order, now)| {
        let machine = now.machine.filter(|_| now.state == RunState::In)?;
        let quiet_ms = quiet.get(&machine).copied().unwrap_or_default();
        let (went_in, watched_ms) = (now.went_in?, now.watched_ms?);
        Some(Watched {
            order,
            run: now.run,
            machine,
            quiet_ms,
            since_ms: match went_in.running {
                // The run it went in with can turn out to have ended up to so long before.
                Some(Running::InIt) => went_in.ms - quiet_ms,
                // A move says it later than the run was put in.
                Some(Running::Stopped) => watched_ms.max(went_in.ms),
                None => watched_ms,
            },
            went_in,
        })
    })
}

fn longest(quiet: &HashMap<Uuid, i64>) -> i64 {
    quiet.values().copied().max().unwrap_or_default()
}

impl Watched {
    /// The first cycle that had not ended yet is the work on this run; another one is not. One that
    /// was going when its machine was said to have stopped has to go on for longer than a stopped
    /// machine looks like running.
    fn work(&self, cycles: &[Cycle], said: &[Said]) -> Work {
        let here = cycles.iter().filter(|c| c.machine_id == self.machine);
        let cycles: Vec<&Cycle> = here.collect();
        let stopped = self.stopped(&cycles, said);
        let in_it = self.went_in.running == Some(Running::InIt);
        let joined = started_last(&cycles, self.went_in.ms).filter(|_| in_it);
        let own = cycles.iter().filter(|c| {
            joined.is_none_or(|joined| c.started_ms >= joined.started_ms)
                && !ended_by(c, self.since_ms)
                && !stopped.get(&c.id).is_some_and(|until| ended_by(c, *until))
        });
        let first = own.clone().min_by_key(|c| c.started_ms);
        let going = first.filter(|c| c.ended_ms.is_none());
        Work {
            finished_ms: first.and_then(|c| c.ended_ms),
            again: own.count() > 1,
            old_run_until_ms: going.and_then(|c| stopped.get(&c.id).copied()),
        }
    }

    /// Until when each of `cycles` can still show, of those that were said to have stopped. An
    /// answer is about the cycle that was going then, and the last one by the time that this run
    /// went in counts, whoever gave it.
    fn stopped(&self, cycles: &[&Cycle], said: &[Said]) -> HashMap<Uuid, i64> {
        let mut stopped = HashMap::new();
        let by_then = |s: &&Said| s.machine == self.machine && s.ms <= self.went_in.ms;
        for said in said.iter().filter(by_then) {
            let going = started_last(cycles, said.ms);
            let Some(going) = going.filter(|c| !ended_by(c, said.ms - self.quiet_ms)) else {
                continue;
            };
            match said.running {
                Running::Stopped => stopped.insert(going.id, said.ms + self.quiet_ms),
                Running::InIt => stopped.remove(&going.id),
            };
        }
        stopped
    }
}

fn started_last<'a>(cycles: &[&'a Cycle], by_ms: i64) -> Option<&'a Cycle> {
    let started = cycles.iter().filter(|c| c.started_ms <= by_ms);
    started.max_by_key(|c| c.started_ms).copied()
}

fn ended_by(cycle: &Cycle, ms: i64) -> bool {
    cycle.ended_ms.is_some_and(|end| end <= ms)
}
