//! The queue of a shop beside its machines: what each machine holds, and which of them started
//! again after their load (014 research R5, 017 research R4).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{ApplianceProfile, Cycle, Order, QueueEntry, Running};
use crate::services::order_replay::{Run, RunState, WentIn};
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
        let (cycles, answers) = match watched.iter().map(|w| w.since_ms).min() {
            Some(oldest_ms) => (
                Cycle::not_ended_by(shop, oldest_ms).await?,
                // One given before that no longer counts for a cycle that ended after it.
                QueueEntry::answers(shop, oldest_ms - longest(&quiet)).await?,
            ),
            None => Default::default(),
        };
        let work = watched.iter().map(|w| {
            let stopped = w.stopped(&answers);
            ((w.order, w.run), w.work(&cycles, stopped))
        });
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

/// The machine was said to have stopped, by the time that a run went in.
#[derive(Clone, Copy)]
struct Stopped {
    ms: i64,
    /// Until when it can still look like running.
    quiet_by_ms: i64,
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
    /// An answer is about the machine: the last one counts for every run that went in after it.
    fn stopped(&self, answers: &[QueueEntry]) -> Option<Stopped> {
        let by_then =
            |e: &&QueueEntry| e.machine_id == Some(self.machine) && e.ts_ms <= self.went_in.ms;
        let last = answers.iter().rfind(by_then)?;
        (last.running == Some(Running::Stopped)).then_some(Stopped {
            ms: last.ts_ms,
            quiet_by_ms: last.ts_ms + self.quiet_ms,
        })
    }

    /// The first cycle that had not ended yet is the work on this run; another one is not.
    fn work(&self, cycles: &[Cycle], stopped: Option<Stopped>) -> Work {
        let own = |c: &&Cycle| c.machine_id == self.machine && self.owns(c, stopped);
        let own = cycles.iter().filter(own);
        let in_it = self.went_in.running == Some(Running::InIt);
        let joined_ms = in_it.then_some(self.went_in.ms).and_then(|ms| {
            let started = own.clone().map(|c| c.started_ms);
            started.filter(|started_ms| *started_ms <= ms).max()
        });
        let later = own.filter(|c| joined_ms.is_none_or(|ms| c.started_ms >= ms));
        let first = later.clone().min_by_key(|c| c.started_ms);
        let old = first
            .filter(|c| c.ended_ms.is_none())
            .and_then(|c| stopped.filter(|s| s.found_going(c)));
        Work {
            finished_ms: first.and_then(|c| c.ended_ms),
            again: later.count() > 1,
            old_run_until_ms: old.map(|stopped| stopped.quiet_by_ms),
        }
    }

    /// It had not ended yet. A cycle that was going when its machine was said to have stopped also
    /// has to go on for longer than a stopped machine looks like running.
    fn owns(&self, cycle: &Cycle, stopped: Option<Stopped>) -> bool {
        let ended_by = |ms| cycle.ended_ms.is_some_and(|end| end <= ms);
        let old = stopped.filter(|s| s.found_going(cycle));
        !ended_by(self.since_ms) && !old.is_some_and(|stopped| ended_by(stopped.quiet_by_ms))
    }
}

impl Stopped {
    fn found_going(&self, cycle: &Cycle) -> bool {
        cycle.started_ms < self.ms
    }
}
