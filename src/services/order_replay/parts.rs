use laravel::str::Uuid;

use super::applying::Replay;
use super::things::Place;
use super::undoing::Standing;
use super::{
    Addition, At, Entry, Mark, NoEffect, PartNow, Piece, QueuePart, QueueSteps, Stage, Step, Thing,
    ThingNow,
};

/// What the mark of an app before 028 called its step.
const IN_PROGRESS: &str = "In progress";

impl PartNow {
    pub(super) fn new(stage: Stage, since_ms: i64) -> Self {
        Self {
            stage,
            since_ms,
            undoes_next: None,
        }
    }
}

/// The laundry of an order, and its things in each queue.
impl<'a> Replay<'a> {
    pub(super) fn steps_of(&self, queue: Uuid) -> Option<&'a QueueSteps> {
        self.sold.queues.iter().find(|q| q.id == queue)
    }

    /// `piece` is in `queue` from `ms` on. It joins those that a mark without things moved together.
    pub(super) fn enter(&mut self, queue: Uuid, piece: Piece, ms: i64) {
        let Some(steps) = self.steps_of(queue) else {
            return;
        };
        let new = ThingNow::new(piece, steps.first(), ms);
        if let Some(part) = self.queues.iter_mut().find(|p| p.queue == queue) {
            let together = part.here().find(|t| t.whole).cloned();
            part.things.push(match together {
                Some(others) => ThingNow { piece, ..others },
                None => new,
            });
            return;
        }
        self.queues.push(QueuePart {
            queue,
            at: Some(At::Step(steps.first())),
            since_ms: ms,
            things: vec![new],
        });
        let queues = &self.sold.queues;
        let place = |part: &QueuePart| queues.iter().position(|q| q.id == part.queue);
        self.queues.sort_by_key(place);
    }

    /// There is more to do for a single item: where it was ready, it is in the step before that again.
    pub(super) fn add(&mut self, added: &Addition) {
        if self.is_gone(added) {
            return;
        }
        let Thing::Piece(piece) = added.to else {
            return;
        };
        for queue in &added.queues {
            let part = self.queues.iter_mut().find(|p| p.queue == *queue);
            let known = part.as_ref().and_then(|p| p.thing(piece)).cloned();
            if let Some(part) = part {
                let from = known.clone();
                let from = from.or_else(|| part.here().find(|t| t.whole).cloned());
                let ready = from.filter(|t| t.place.at == At::Ready);
                let with = |t: &ThingNow, ready: &ThingNow| {
                    t.piece == ready.piece || (ready.whole && t.whole && t.last == ready.last)
                };
                if let Some(ready) = ready {
                    let things = part.things.iter_mut().filter(|t| t.is_here());
                    let back = things.filter(|t| t.place.at == At::Ready && with(t, &ready));
                    back.for_each(|t| t.goes_back(added.ms));
                }
            }
            if known.is_none() {
                self.enter(*queue, piece, added.ms);
            }
        }
    }

    /// Moves what the mark names and that is at the step it comes from.
    pub(super) fn serve(
        &mut self,
        standing: &Standing,
        mark: &Mark,
        finishes: bool,
    ) -> Result<(), NoEffect> {
        let entry = standing.entry;
        let of = |q: &&QueueSteps| mark.queue.map_or(q.original, |queue| q.id == queue);
        let steps = self.sold.queues.iter().find(of);
        let steps = steps.ok_or(NoEffect::NoService)?;
        let part = self.queues.iter_mut().find(|p| p.queue == steps.id);
        let part = part.ok_or(NoEffect::NoService)?;
        // In progress of the first queue has its id.
        let from = match finishes {
            true => mark.from.unwrap_or(steps.id),
            false => mark.from.unwrap_or_else(|| steps.first()),
        };
        let from = steps.then(At::Step(from), entry.ts_ms);
        let named = |t: &ThingNow| {
            let things = mark.things.as_ref();
            things.is_none_or(|of| of.contains(&t.piece)) && !standing.without.contains(&t.piece)
        };
        let mut things: Vec<_> = part.things.iter_mut().filter(|t| named(t)).collect();
        if things.is_empty() {
            return Err(NoEffect::NoService);
        }
        things.retain(|t| t.is_here());
        let at = |t: &ThingNow| steps.then(t.place.at, entry.ts_ms);
        let lowest = things.iter().map(|t| steps.place(at(t))).min();
        let lowest = lowest.ok_or(NoEffect::Released)?;
        things.retain(|t| at(t) == from);
        if things.is_empty() {
            return Err(match finishes {
                _ if lowest < steps.place(from) => NoEffect::NotStarted,
                true => NoEffect::AlreadyFinished,
                false => NoEffect::AlreadyStarted,
            });
        }
        let (to, name) = match finishes {
            true => (At::Ready, "Ready"),
            false => (At::Step(mark.to.unwrap_or(steps.id)), IN_PROGRESS),
        };
        let moved = things.iter().map(|t| t.piece).collect();
        for thing in things {
            let place = Place {
                at: to,
                name: Some(mark.name.clone().unwrap_or_else(|| name.to_owned())),
                by: Some(entry.id),
            };
            thing.goes_to(place, entry.ts_ms, mark.things.is_none());
        }
        self.moved.insert(entry.id, moved);
        self.handled = true;
        Ok(())
    }

    /// `entry` did something to the laundry, unless it is about something else.
    pub(super) fn follow(&mut self, entry: &Entry) {
        let stage = self.laundry_stage();
        let releases = matches!(entry.step, Step::Released { .. });
        let Some(laundry) = &mut self.laundry else {
            return;
        };
        match entry.step {
            Step::Named | Step::Undo { .. } | Step::Started(_) | Step::Finished(_) => return,
            _ if releases && (laundry.stage == stage || stage != Stage::Released) => {}
            _ => laundry.undoes_next = Some(entry.id),
        }
        if laundry.stage != stage {
            laundry.stage = stage;
            laundry.since_ms = entry.ts_ms;
        }
    }

    /// Does `what`, and sets since when the order and each of its queues are where they are then.
    pub(super) fn at<T>(&mut self, ms: i64, what: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.stage();
        let lowest = |replay: &Self| -> Vec<(Uuid, Option<At>)> {
            let parts = replay.queues.iter();
            parts.map(|p| (p.queue, replay.lowest(p, ms))).collect()
        };
        let parts = lowest(self);
        let done = what(self);
        let now = lowest(self);
        for (part, (queue, at)) in self.queues.iter_mut().zip(now) {
            let moved = parts.iter().any(|(q, was)| *q == queue && *was != at);
            if moved {
                part.since_ms = ms;
            }
            part.at = at;
        }
        if self.stage() != before {
            self.since_ms = ms;
        }
        done
    }

    /// The step of `part` as it was at `ms`.
    fn lowest(&self, part: &QueuePart, ms: i64) -> Option<At> {
        let steps = self.steps_of(part.queue)?;
        let at = part.here().map(|t| steps.then(t.place.at, ms));
        at.min_by_key(|at| steps.place(*at))
    }

    /// An order is ready when each of its parts is.
    pub(super) fn stage(&self) -> Stage {
        let laundry = self.laundry.is_some().then(|| self.laundry_stage());
        let queues = self.queues.iter().filter_map(|part| {
            let steps = self.steps_of(part.queue)?;
            Some(steps.stage(self.lowest(part, i64::MAX)))
        });
        laundry
            .into_iter()
            .chain(queues)
            .min()
            .unwrap_or(Stage::Ready)
    }

    /// With the steps of now.
    pub(super) fn finish(&mut self) {
        for at in 0..self.queues.len() {
            self.queues[at].at = self.lowest(&self.queues[at], i64::MAX);
            let queue = self.queues[at].queue;
            if let Some(steps) = self.steps_of(queue) {
                let things = self.queues[at].things.iter_mut();
                things.for_each(|t| t.finish(steps));
            }
        }
    }
}
