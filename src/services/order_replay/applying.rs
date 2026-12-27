use std::collections::HashMap;

use laravel::str::Uuid;

use super::undoing::Standing;
use super::{
    Addition, Entry, NoEffect, Outcome, PartNow, Piece, PutIn, QueuePart, ReleaseNow, Run, RunNow,
    RunState, Said, Sold, Stage, Stay, Step,
};
use crate::models::{MachineKind, Others, Running};

/// The parts of an order while its standing steps are applied one after the other.
pub(super) struct Replay<'a> {
    pub(super) sold: &'a Sold,
    pub(super) added: &'a [Addition],
    pub(super) runs: Vec<RunNow>,
    packed: bool,
    pub(super) handled: bool,
    pub(super) since_ms: i64,
    pub(super) laundry: Option<PartNow>,
    pub(super) queues: Vec<QueuePart>,
    pub(super) releases: Vec<ReleaseNow>,
    pub(super) stays: Vec<Stay>,
    pub(super) said: Vec<Said>,
    pub(super) outcomes: HashMap<Uuid, Outcome>,
    /// What each mark moved.
    pub(super) moved: HashMap<Uuid, Vec<Piece>>,
}

impl<'a> Replay<'a> {
    /// With all of the order at its first step.
    pub(super) fn new(sold: &'a Sold, added: &'a [Addition]) -> Self {
        let waiting = |kind, count| {
            (1..=count).map(move |no| RunNow {
                run: Run { kind, no },
                state: RunState::Waiting,
                machine: None,
                put_in: None,
                reason: None,
                released: None,
            })
        };
        let mut replay = Self {
            sold,
            added,
            runs: waiting(MachineKind::Washer, sold.washes)
                .chain(waiting(MachineKind::Dryer, sold.dries))
                .collect(),
            packed: false,
            handled: false,
            since_ms: sold.ms,
            laundry: (sold.washes + sold.dries > 0).then(|| PartNow::new(Stage::ToFold, sold.ms)),
            queues: Vec::new(),
            releases: Vec::new(),
            stays: Vec::new(),
            said: Vec::new(),
            outcomes: HashMap::new(),
            moved: HashMap::new(),
        };
        let first = replay.laundry_stage();
        if let Some(laundry) = &mut replay.laundry {
            laundry.stage = first;
        }
        for (piece, queues) in &sold.things {
            queues
                .iter()
                .for_each(|q| replay.enter(*q, *piece, sold.ms));
        }
        replay
    }

    pub(super) fn take(&mut self, standing: &Standing) {
        let entry = standing.entry;
        self.said.extend(self.said_by(entry));
        let outcome = self.at(entry.ts_ms, |replay| match replay.apply(standing) {
            Ok(()) => {
                replay.follow(entry);
                Outcome::Stands
            }
            Err(why) => Outcome::NoEffect(why),
        });
        self.outcomes.insert(entry.id, outcome);
    }

    /// The stay in a machine that `entry` starts.
    fn stay(&self, entry: &Entry) -> Option<Stay> {
        let (Step::PutIn {
            run,
            machine,
            running,
            others,
        }
        | Step::Move {
            run,
            machine,
            running,
            others,
        }) = entry.step
        else {
            return None;
        };
        let mut held = self.runs.iter().filter(|r| r.state == RunState::In);
        Some(Stay {
            run,
            machine,
            ms: entry.ts_ms,
            arrived_ms: entry.arrived_ms,
            running,
            joins: others == Some(Others::Together)
                || held.any(|r| r.run != run && r.machine == Some(machine)),
            still_in: Vec::new(),
            inside: vec![(entry.ts_ms, None)],
        })
    }

    /// "Already in it" with other clothes is no answer of its own: it is so as it was for those.
    fn said_by(&self, entry: &Entry) -> Option<Said> {
        let stay = self.stay(entry)?;
        let running = stay.running?;
        (running == Running::Stopped || !stay.joins).then_some(Said {
            machine: stay.machine,
            ms: stay.ms,
            arrived_ms: stay.arrived_ms,
            running,
        })
    }

    fn apply(&mut self, standing: &Standing) -> Result<(), NoEffect> {
        let entry = standing.entry;
        match &entry.step {
            Step::Named => {}
            Step::Undo { .. } => return Err(NoEffect::NotLast),
            _ if self.stage() == Stage::Released => return Err(NoEffect::Released),
            Step::PutIn { .. } => self.put_in(entry)?,
            Step::Move { .. } => self.moved(entry)?,
            Step::TakeOut { run } => {
                self.in_machine(*run)?.state = RunState::Out;
                self.goes_out(*run, entry.ts_ms);
            }
            Step::StillIn { run } => {
                self.in_machine(*run)?;
                if let Some(stay) = self.last_stay(*run) {
                    stay.still_in.push(entry.ts_ms);
                }
            }
            Step::NotDone { run, reason } => {
                let now = self.run(*run)?;
                if now.state != RunState::Waiting {
                    return Err(NoEffect::NotWaiting);
                }
                now.state = RunState::NotDone;
                now.reason = Some(reason.clone());
            }
            Step::Started(mark) => self.serve(standing, mark, false)?,
            Step::Finished(mark) => self.serve(standing, mark, true)?,
            Step::Packed if self.runs.is_empty() => return Err(NoEffect::NoSuchRun),
            Step::Packed if self.packed => return Err(NoEffect::Packed),
            Step::Packed if self.any(RunState::Waiting) => return Err(NoEffect::RunsWaiting),
            Step::Packed => {
                self.packed = true;
                self.handled = true;
                self.all_out(entry.ts_ms);
            }
            Step::Released { reason, things } => {
                self.release(entry, reason.as_ref(), things.as_deref())?;
            }
        }
        Ok(())
    }

    fn put_in(&mut self, entry: &Entry) -> Result<(), NoEffect> {
        let stay = self.stay(entry).ok_or(NoEffect::NoSuchRun)?;
        if self.packed {
            return Err(NoEffect::Packed);
        }
        let now = self.run(stay.run)?;
        if !matches!(now.state, RunState::Waiting | RunState::NotDone) {
            return Err(NoEffect::AlreadyPutIn);
        }
        *now = RunNow {
            run: stay.run,
            state: RunState::In,
            machine: Some(stay.machine),
            put_in: Some(PutIn {
                entry: entry.id,
                ms: entry.ts_ms,
            }),
            reason: None,
            released: None,
        };
        self.handled = true;
        self.take_out_washes_before(stay.run, entry.ts_ms);
        self.stays.push(stay);
        Ok(())
    }

    /// Moved back without an answer, it is in there as it was before.
    fn moved(&mut self, entry: &Entry) -> Result<(), NoEffect> {
        let mut stay = self.stay(entry).ok_or(NoEffect::NoSuchRun)?;
        let now = self.run(stay.run)?;
        now.put_in.ok_or(NoEffect::NotPutIn)?;
        now.machine = Some(stay.machine);
        let out = now.state != RunState::In;
        self.goes_out(stay.run, entry.ts_ms);
        let same = |s: &Stay| (s.run, s.machine) == (stay.run, stay.machine);
        let before = self.stays.iter().rposition(same);
        if let Some(at) = before.filter(|_| stay.running.is_none()) {
            stay = self.stays.remove(at);
            stay.inside.push((entry.ts_ms, None));
        }
        let run = stay.run;
        self.stays.push(stay);
        if out {
            self.goes_out(run, entry.ts_ms);
        }
        Ok(())
    }

    /// A dry follows the wash of its number; the last one also follows every wash after that (R3).
    fn take_out_washes_before(&mut self, dry: Run, ms: i64) {
        if dry.kind != MachineKind::Dryer {
            return;
        }
        let dries = self.runs.iter().filter(|r| r.run.kind == dry.kind).count() as i64;
        self.out(ms, |wash| {
            let follows = wash.no == dry.no || (dry.no == dries && wash.no > dry.no);
            wash.kind == MachineKind::Washer && follows
        });
    }

    fn all_out(&mut self, ms: i64) {
        self.out(ms, |_| true);
    }

    pub(super) fn out(&mut self, ms: i64, which: impl Fn(Run) -> bool) {
        let held = self.runs.iter_mut().filter(|r| r.state == RunState::In);
        let mut out = Vec::new();
        for now in held.filter(|r| which(r.run)) {
            now.state = RunState::Out;
            out.push(now.run);
        }
        for run in out {
            self.goes_out(run, ms);
        }
    }

    fn goes_out(&mut self, run: Run, ms: i64) {
        let inside = self.last_stay(run).and_then(|s| s.inside.last_mut());
        if let Some((_, left)) = inside {
            left.get_or_insert(ms);
        }
    }

    fn last_stay(&mut self, run: Run) -> Option<&mut Stay> {
        self.stays.iter_mut().rfind(|s| s.run == run)
    }

    fn run(&mut self, run: Run) -> Result<&mut RunNow, NoEffect> {
        let found = self.runs.iter_mut().find(|r| r.run == run);
        let found = found.ok_or(NoEffect::NoSuchRun)?;
        match found.released {
            Some(_) => Err(NoEffect::Released),
            None => Ok(found),
        }
    }

    fn in_machine(&mut self, run: Run) -> Result<&mut RunNow, NoEffect> {
        let now = self.run(run)?;
        if now.state == RunState::In {
            Ok(now)
        } else {
            Err(NoEffect::NotInMachine)
        }
    }

    fn any(&self, state: RunState) -> bool {
        self.runs.iter().any(|r| r.state == state)
    }

    /// The earliest stage with something to do, of what is still in the shop.
    pub(super) fn laundry_stage(&self) -> Stage {
        let left = || self.runs.iter().filter(|r| r.released.is_none());
        let has = |kind, state| left().any(|r| r.run.kind == kind && r.state == state);
        if left().next().is_none() {
            Stage::Released
        } else if self.packed {
            Stage::Ready
        } else if has(MachineKind::Washer, RunState::Waiting) {
            Stage::ToWash
        } else if has(MachineKind::Washer, RunState::In) {
            Stage::Washing
        } else if has(MachineKind::Dryer, RunState::Waiting) {
            Stage::ToDry
        } else if has(MachineKind::Dryer, RunState::In) {
            Stage::Drying
        } else {
            Stage::ToFold
        }
    }
}
