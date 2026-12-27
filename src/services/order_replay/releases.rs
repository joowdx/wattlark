//! What is out of the shop: single items and loads by themselves (028 research R6, R7).

use laravel::str::Uuid;

use super::applying::Replay;
use super::{Addition, At, Entry, NoEffect, OrderNow, Run, RunState, Stage, Thing};
use crate::models::MachineKind;

/// A release that stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseNow {
    pub entry: Uuid,
    pub ms: i64,
    /// Something of it was not ready.
    pub early: bool,
    /// What it took: without what was out already.
    pub things: Vec<Thing>,
}

/// A wash with its dry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Load {
    /// From 1.
    pub no: i64,
    pub runs: Vec<Run>,
    /// The release that took the last of it.
    pub released: Option<Uuid>,
}

impl Replay<'_> {
    /// Washes first, then each single item once.
    fn left(&self) -> Vec<Thing> {
        let runs = self.runs.iter().filter(|r| r.released.is_none());
        let mut left: Vec<Thing> = runs.map(|r| Thing::Run(r.run)).collect();
        for thing in self.queues.iter().flat_map(|p| p.here()) {
            let piece = Thing::Piece(thing.piece);
            if !left.contains(&piece) {
                left.push(piece);
            }
        }
        left
    }

    fn is_ready(&self, thing: &Thing) -> bool {
        match thing {
            Thing::Run(_) => self.laundry_stage() == Stage::Ready,
            Thing::Piece(piece) => {
                let mut of = self.queues.iter().filter_map(|p| p.thing(*piece));
                of.all(|t| t.place.at == At::Ready)
            }
        }
    }

    /// Takes `things` out, or all that is left.
    pub(super) fn release(
        &mut self,
        entry: &Entry,
        reason: Option<&String>,
        things: Option<&[Thing]>,
    ) -> Result<(), NoEffect> {
        let (mut taken, left): (Vec<_>, Vec<_>) = self
            .left()
            .into_iter()
            .partition(|thing| things.is_none_or(|of| of.contains(thing)));
        if taken.is_empty() {
            return Err(NoEffect::Released);
        }
        let early = !taken.iter().all(|thing| self.is_ready(thing));
        taken.extend(self.later_runs(entry.ts_ms, &taken, &left));
        let has = |run: Run| taken.contains(&Thing::Run(run));
        self.out(entry.ts_ms, has);
        for run in self.runs.iter_mut().filter(|r| has(r.run)) {
            run.released = Some(entry.id);
            if run.state == RunState::Waiting {
                run.state = RunState::NotDone;
                run.reason = reason.cloned();
            }
        }
        for thing in self.queues.iter_mut().flat_map(|p| &mut p.things) {
            if taken.contains(&Thing::Piece(thing.piece)) {
                thing.released = Some(entry.id);
            }
        }
        self.releases.push(ReleaseNow {
            entry: entry.id,
            ms: entry.ts_ms,
            early,
            things: taken,
        });
        Ok(())
    }

    /// The washes and dries that are added after `ms` to something of `taken`, or once nothing else is
    /// left: they are out with it.
    fn later_runs(&self, ms: i64, taken: &[Thing], left: &[Thing]) -> Vec<Thing> {
        let later = self.added.iter().filter(|added| added.ms >= ms);
        let runs = |added: &Addition| added.runs.clone().into_iter().map(Thing::Run);
        let all: Vec<Thing> = later.clone().flat_map(runs).collect();
        let none_left = left.iter().all(|thing| all.contains(thing));
        let with = |added: &Addition| {
            let run = added.run.map(Thing::Run);
            taken.contains(&added.to) || run.is_some_and(|run| taken.contains(&run))
        };
        let out = later.filter(|added| none_left || with(added));
        let mut out: Vec<Thing> = out.flat_map(runs).collect();
        out.retain(|thing| left.contains(thing));
        out
    }

    /// Whether what `added` was added to is out, or all that the order had.
    pub(super) fn is_gone(&self, added: &Addition) -> bool {
        let is_out = |run: Run| {
            let mut runs = self.runs.iter();
            runs.any(|r| r.run == run && r.released.is_some())
        };
        let own = match added.to {
            Thing::Run(run) => is_out(run),
            Thing::Piece(piece) => {
                let mut of = self.queues.iter().filter_map(|p| p.thing(piece));
                of.any(|t| !t.is_here()) || added.run.is_some_and(is_out)
            }
        };
        own || (!self.releases.is_empty() && self.left().is_empty())
    }
}

impl OrderNow {
    /// The release that took the last thing; None while something is in the shop.
    pub fn release(&self) -> Option<&ReleaseNow> {
        let last = self.releases.last();
        last.filter(|_| self.stage == Stage::Released)
    }

    /// Whether `thing` is still in the shop.
    pub fn is_here(&self, thing: Thing) -> bool {
        self.left().contains(&thing)
    }

    /// Whether nothing is left to do for `thing`, in any queue it is in.
    pub fn is_ready(&self, thing: &Thing) -> bool {
        match thing {
            Thing::Run(_) => {
                let laundry = self.laundry.as_ref();
                laundry.is_none_or(|part| part.stage >= Stage::Ready)
            }
            Thing::Piece(piece) => {
                let mut of = self.queues.iter().filter_map(|p| p.thing(*piece));
                of.all(|t| t.at == At::Ready)
            }
        }
    }

    /// Every thing that is still in the shop.
    pub fn left(&self) -> Vec<Thing> {
        let mut left = self.things();
        left.retain(|thing| !self.releases.iter().any(|r| r.things.contains(thing)));
        let gone = |run: Run| self.run(run).is_some_and(|r| r.released.is_some());
        left.retain(|thing| !matches!(thing, Thing::Run(run) if gone(*run)));
        left
    }

    /// Washes first, then each single item once.
    pub fn things(&self) -> Vec<Thing> {
        let mut things: Vec<Thing> = self.runs.iter().map(|r| Thing::Run(r.run)).collect();
        for thing in self.queues.iter().flat_map(|p| &p.things) {
            let piece = Thing::Piece(thing.piece);
            if !things.contains(&piece) {
                things.push(piece);
            }
        }
        things
    }

    /// Paired by number: the last dry takes the washes that are left, the last wash the dries.
    pub fn loads(&self) -> Vec<Load> {
        let of = |kind| self.runs.iter().filter(move |r| r.run.kind == kind).count() as i64;
        let (washes, dries) = (of(MachineKind::Washer), of(MachineKind::Dryer));
        let count = if washes > 0 && dries > 0 {
            washes.min(dries)
        } else {
            washes.max(dries)
        };
        let load = |no: i64| {
            let runs = self.runs.iter().filter(|r| r.run.no.min(count) == no);
            let out: Option<Vec<Uuid>> = runs.clone().map(|r| r.released).collect();
            let mut last = self.releases.iter().rev().map(|r| r.entry);
            Load {
                no,
                runs: runs.map(|r| r.run).collect(),
                released: out.and_then(|out| last.find(|id| out.contains(id))),
            }
        };
        (1..=count).map(load).collect()
    }
}
