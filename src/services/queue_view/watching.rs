//! Which cycles of a machine are the work on the clothes that went in it (014 research R5, 017
//! research R4).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{Cycle, Running};
use crate::services::order_replay::{Run, RunState, Said, Stay};
use crate::services::order_states::OrderState;

/// What the machine that holds a run did since.
#[derive(Clone, Copy)]
pub(super) struct Work {
    /// When its work on this run ended.
    pub finished_ms: Option<i64>,
    /// It started again after that.
    pub again: bool,
    /// Until when the run that was going before can still show.
    pub old_run_until_ms: Option<i64>,
}

/// A stay of a run in a machine, and from when that machine's cycles matter to it.
pub(super) struct Watched<'a> {
    order: Uuid,
    stay: &'a Stay,
    /// It is still in there.
    held: bool,
    /// How long that machine still looks like running after it stopped.
    quiet_ms: i64,
    /// When it went in and what was said then: of the clothes that it joined, if it did.
    went_in_ms: i64,
    running: Option<Running>,
    /// From when the cycles count, until it is said to be still in it.
    from_ms: i64,
}

/// The work of the machines on the runs of `orders` that they hold.
pub(super) fn work<'a>(
    orders: impl Iterator<Item = &'a OrderState> + Clone,
    quiet: &HashMap<Uuid, i64>,
    cycles: &[Cycle],
) -> HashMap<(Uuid, Run), Work> {
    let said = said(orders.clone());
    let watched = watched(orders, quiet);
    let held = watched.iter().filter(|w| w.held);
    held.map(|w| ((w.order, w.stay.run), w.work(cycles, &said)))
        .collect()
}

/// What was said of machines that ran, in the order it was said.
fn said<'a>(orders: impl Iterator<Item = &'a OrderState>) -> Vec<Said> {
    let mut said: Vec<Said> = orders.flat_map(|o| o.now.said.iter().copied()).collect();
    said.sort_by_key(|s| (s.ms, s.arrived_ms));
    said
}

/// The stays of `orders` in machines, those that went in first at the front.
pub(super) fn watched<'a>(
    orders: impl Iterator<Item = &'a OrderState>,
    quiet: &HashMap<Uuid, i64>,
) -> Vec<Watched<'a>> {
    let stays = orders.flat_map(|o| o.now.stays.iter().map(move |stay| (o, stay)));
    let watched = stays.filter_map(|(order, stay)| {
        let now = order.now.run(stay.run)?;
        let last = order.now.stays.iter().rfind(|s| s.run == stay.run);
        Some(Watched {
            order: order.order.id,
            stay,
            held: now.state == RunState::In && last == Some(stay),
            quiet_ms: quiet.get(&stay.machine).copied().unwrap_or_default(),
            went_in_ms: stay.ms,
            running: stay.running,
            from_ms: now.put_in?.ms,
        })
    });
    let mut watched: Vec<_> = watched.collect();
    watched.sort_by_key(|w| (w.stay.ms, w.stay.joins, w.stay.arrived_ms));
    for at in 1..watched.len() {
        let (before, rest) = watched.split_at_mut(at);
        rest[0].join(before);
    }
    watched
}

/// From when cycles matter to a run that is still in its machine.
pub(super) fn oldest(watched: &[Watched]) -> Option<i64> {
    let held = watched.iter().filter(|w| w.held);
    held.map(Watched::since_ms).min()
}

impl Watched<'_> {
    /// "Already in it" with other clothes: it is so as it was by then for those of `before` that
    /// were in there, unless the old run cannot have shown any more since those went in.
    fn join(&mut self, before: &[Self]) {
        if !self.stay.joins || self.running != Some(Running::InIt) {
            return;
        }
        let by_ms = self.stay.ms;
        let run = (self.order, self.stay.run);
        let others = before.iter().filter(|other| {
            other.stay.machine == self.stay.machine && (other.order, other.stay.run) != run
        });
        let there = others.filter_map(|other| Some((other.known_in_ms(by_ms)?, other)));
        let last = there.max_by_key(|(known_ms, _)| *known_ms);
        if let Some((_, other)) = last.filter(|(ms, _)| *ms >= by_ms - self.quiet_ms) {
            self.went_in_ms = other.went_in_ms;
            self.running = other.running;
            self.from_ms = other.watched_ms(by_ms);
        }
    }

    /// When it last went in or was said to be still in it, if it was in there at `by_ms`.
    fn known_in_ms(&self, by_ms: i64) -> Option<i64> {
        let mut inside = self.stay.inside.iter().rev();
        let (in_ms, left_ms) = inside.find(|(in_ms, _)| *in_ms <= by_ms)?;
        let there = left_ms.is_none_or(|left_ms| left_ms > by_ms);
        there.then(|| self.still_in_ms(by_ms).unwrap_or(*in_ms).max(*in_ms))
    }

    fn still_in_ms(&self, by_ms: i64) -> Option<i64> {
        let said = self.stay.still_in.iter().copied();
        said.filter(|ms| *ms <= by_ms).max()
    }

    /// From when its machine's cycles are watched, as it was at `by_ms`.
    fn watched_ms(&self, by_ms: i64) -> i64 {
        self.still_in_ms(by_ms).unwrap_or(self.from_ms)
    }

    /// Whether its work is the run that it went in with. Once it was said to be still in it, its
    /// work is what comes then.
    fn in_it(&self) -> bool {
        self.running == Some(Running::InIt) && self.watched_ms(i64::MAX) <= self.went_in_ms
    }

    fn since_ms(&self) -> i64 {
        let watched_ms = self.watched_ms(i64::MAX);
        match self.running {
            // The run it went in with can turn out to have ended up to so long before.
            Some(Running::InIt) if self.in_it() => self.went_in_ms - self.quiet_ms,
            // A move says it later than the run was put in.
            Some(Running::Stopped) => watched_ms.max(self.went_in_ms),
            _ => watched_ms,
        }
    }

    /// The first cycle that had not ended yet is the work on this run; another one is not. "Already
    /// in it" is about the last one that had started by then. One that was going when its machine was
    /// said to have stopped has to go on for longer than a stopped machine looks like running.
    fn work(&self, cycles: &[Cycle], said: &[Said]) -> Work {
        let here = cycles.iter().filter(|c| c.machine_id == self.stay.machine);
        let cycles: Vec<&Cycle> = here.collect();
        let stopped = self.stopped(&cycles, said);
        let already_in = self.stay.running == Some(Running::InIt);
        let joined = started_last(&cycles, self.stay.ms).filter(|_| already_in);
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
        let by_then = |s: &&Said| s.machine == self.stay.machine && s.ms <= self.went_in_ms;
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
