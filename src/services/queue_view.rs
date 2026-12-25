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
        let Some(from_ms) = oldest(&watched(&orders, &quiet)) else {
            return Ok(Self::beside(orders));
        };
        let longest = quiet.values().copied().max().unwrap_or_default();
        // Clothes can have joined others that went in up to so long before, and what was said up to
        // so long before that still counts.
        let left = order_states::that_said(shop, from_ms - 2 * longest, longest, &orders).await?;
        let watched = watched(orders.iter().chain(&left), &quiet);
        let from_ms = oldest(&watched).unwrap_or(from_ms);
        let cycles = Cycle::not_ended_by(shop, from_ms).await?;
        let said = said(orders.iter().chain(&left));
        let held = watched.iter().filter(|w| w.held);
        let work = held.map(|w| ((w.order, w.run), w.work(&cycles, &said)));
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

/// A run that went in a machine, and from when that machine's cycles matter to it.
struct Watched {
    order: Uuid,
    run: Run,
    machine: Uuid,
    /// It is still in there.
    held: bool,
    /// How long that machine still looks like running after it stopped.
    quiet_ms: i64,
    put_in_ms: i64,
    watched_ms: i64,
    went_in: WentIn,
}

/// What was said of machines that ran, in the order it was said.
fn said<'a>(orders: impl Iterator<Item = &'a OrderState>) -> Vec<Said> {
    let mut said: Vec<Said> = orders.flat_map(|o| o.now.said.iter().copied()).collect();
    said.sort_by_key(|s| (s.ms, s.arrived_ms));
    said
}

/// The runs of `orders` that went in a machine, those that went in first at the front.
fn watched<'a>(
    orders: impl IntoIterator<Item = &'a OrderState>,
    quiet: &HashMap<Uuid, i64>,
) -> Vec<Watched> {
    let runs = orders
        .into_iter()
        .flat_map(|o| o.now.runs.iter().map(|run| (o.order.id, run)));
    let watched = runs.filter_map(|(order, now)| {
        let machine = now.machine?;
        Some(Watched {
            order,
            run: now.run,
            machine,
            held: now.state == RunState::In,
            quiet_ms: quiet.get(&machine).copied().unwrap_or_default(),
            put_in_ms: now.put_in?.ms,
            watched_ms: now.watched_ms?,
            went_in: now.went_in?,
        })
    });
    let mut watched: Vec<_> = watched.collect();
    watched.sort_by_key(|w| (w.went_in.ms, w.went_in.together));
    for at in 1..watched.len() {
        let (before, rest) = watched.split_at_mut(at);
        rest[0].join(before);
    }
    watched
}

fn oldest(watched: &[Watched]) -> Option<i64> {
    let held = watched.iter().filter(|w| w.held);
    held.map(Watched::since_ms).min()
}

impl Watched {
    /// "Both are in it": it is so as it was for the clothes that went in `before`, unless the old
    /// run cannot have shown any more since those went in.
    fn join(&mut self, before: &[Self]) {
        if !self.went_in.together || !self.in_it() {
            return;
        }
        let first = before.iter().rev().find(|first| {
            first.machine == self.machine
                && first.order != self.order
                && first.went_in.ms >= self.went_in.ms - self.quiet_ms
        });
        if let Some(first) = first {
            let by_then = first.watched_ms <= self.went_in.ms;
            self.watched_ms = if by_then {
                first.watched_ms
            } else {
                first.put_in_ms
            };
            self.went_in = first.went_in;
        }
    }

    /// Whether its work is the run that it went in with. Once it was said to be still in it, its
    /// work is what comes then.
    fn in_it(&self) -> bool {
        self.went_in.running == Some(Running::InIt) && self.watched_ms <= self.went_in.ms
    }

    fn since_ms(&self) -> i64 {
        match self.went_in.running {
            // The run it went in with can turn out to have ended up to so long before.
            Some(Running::InIt) if self.in_it() => self.went_in.ms - self.quiet_ms,
            // A move says it later than the run was put in.
            Some(Running::Stopped) => self.watched_ms.max(self.went_in.ms),
            _ => self.watched_ms,
        }
    }

    /// The first cycle that had not ended yet is the work on this run; another one is not. One that
    /// was going when its machine was said to have stopped has to go on for longer than a stopped
    /// machine looks like running.
    fn work(&self, cycles: &[Cycle], said: &[Said]) -> Work {
        let here = cycles.iter().filter(|c| c.machine_id == self.machine);
        let cycles: Vec<&Cycle> = here.collect();
        let stopped = self.stopped(&cycles, said);
        let joined = started_last(&cycles, self.went_in.ms).filter(|_| self.in_it());
        let own = cycles.iter().filter(|c| {
            joined.is_none_or(|joined| c.started_ms >= joined.started_ms)
                && !ended_by(c, self.since_ms())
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
