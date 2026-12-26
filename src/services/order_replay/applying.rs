use std::collections::HashMap;

use laravel::str::Uuid;

use super::{
    Addition, Entry, NoEffect, Outcome, PartNow, PutIn, Run, RunNow, RunState, Said, Sold, Stage,
    Stay, Step,
};
use crate::models::{MachineKind, Others, Running};

/// The parts of an order while its standing steps are applied one after the other.
pub(super) struct Replay {
    pub(super) runs: Vec<RunNow>,
    packed: bool,
    released: bool,
    pub(super) handled: bool,
    pub(super) since_ms: i64,
    pub(super) laundry: Option<PartNow>,
    pub(super) services: Option<PartNow>,
    pub(super) stays: Vec<Stay>,
    pub(super) said: Vec<Said>,
    pub(super) outcomes: HashMap<Uuid, Outcome>,
}

impl Replay {
    pub(super) fn of(sold: Sold, added: &[Addition], standing: &[&Entry]) -> Self {
        let waiting = |kind, count| {
            (1..=count).map(move |no| RunNow {
                run: Run { kind, no },
                state: RunState::Waiting,
                machine: None,
                put_in: None,
                reason: None,
            })
        };
        let mut replay = Self {
            runs: waiting(MachineKind::Washer, sold.washes)
                .chain(waiting(MachineKind::Dryer, sold.dries))
                .collect(),
            packed: false,
            released: false,
            handled: false,
            since_ms: sold.ms,
            laundry: (sold.washes + sold.dries > 0).then(|| PartNow::new(Stage::ToFold, sold.ms)),
            services: sold.tracked.then(|| PartNow::new(Stage::ToDo, sold.ms)),
            stays: Vec::new(),
            said: Vec::new(),
            outcomes: HashMap::new(),
        };
        let first = replay.laundry_stage();
        if let Some(laundry) = &mut replay.laundry {
            laundry.stage = first;
        }
        replay.take_all(standing, added);
        replay
    }

    pub(super) fn take(&mut self, entry: &Entry) {
        let before = self.stage();
        self.said.extend(self.said_by(entry));
        let outcome = match self.apply(entry) {
            Ok(()) => Outcome::Stands,
            Err(why) => Outcome::NoEffect(why),
        };
        if outcome == Outcome::Stands {
            self.follow(entry);
        }
        if self.stage() != before {
            self.since_ms = entry.ts_ms;
        }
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

    fn apply(&mut self, entry: &Entry) -> Result<(), NoEffect> {
        match &entry.step {
            Step::Named => {}
            Step::Undo { .. } => return Err(NoEffect::NotLast),
            _ if self.released => return Err(NoEffect::Released),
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
            Step::Started | Step::Finished => self.serve(&entry.step)?,
            Step::Packed if self.runs.is_empty() => return Err(NoEffect::NoSuchRun),
            Step::Packed if self.packed => return Err(NoEffect::Packed),
            Step::Packed if self.any(RunState::Waiting) => return Err(NoEffect::RunsWaiting),
            Step::Packed => {
                self.packed = true;
                self.handled = true;
                self.all_out(entry.ts_ms);
            }
            Step::Released { reason } => {
                self.released = true;
                for run in self.runs.iter_mut() {
                    if run.state == RunState::Waiting {
                        run.state = RunState::NotDone;
                        run.reason.clone_from(reason);
                    }
                }
                self.all_out(entry.ts_ms);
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

    fn out(&mut self, ms: i64, which: impl Fn(Run) -> bool) {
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
        found.ok_or(NoEffect::NoSuchRun)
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

    /// The earliest stage with something to do.
    pub(super) fn laundry_stage(&self) -> Stage {
        let has = |kind, state| {
            let mut runs = self.runs.iter();
            runs.any(|r| r.run.kind == kind && r.state == state)
        };
        if self.released {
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
