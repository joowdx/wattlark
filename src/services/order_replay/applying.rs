use std::collections::HashMap;

use laravel::str::Uuid;

use super::{Entry, NoEffect, Outcome, PutIn, Run, RunNow, RunState, Said, Sold, Stage, Step};
use crate::models::{MachineKind, Running};

/// The runs of an order while its standing steps are applied one after the other.
pub(super) struct Replay {
    pub(super) runs: Vec<RunNow>,
    packed: bool,
    released: bool,
    pub(super) handled: bool,
    pub(super) since_ms: i64,
    pub(super) last: Option<Uuid>,
    pub(super) outcomes: HashMap<Uuid, Outcome>,
}

impl Replay {
    pub(super) fn of(sold: Sold, standing: &[&Entry]) -> Self {
        let waiting = |kind, count| {
            (1..=count).map(move |no| RunNow {
                run: Run { kind, no },
                state: RunState::Waiting,
                machine: None,
                put_in: None,
                watched_ms: None,
                said: None,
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
            last: None,
            outcomes: HashMap::new(),
        };
        for entry in standing {
            replay.take(entry);
        }
        replay
    }

    fn take(&mut self, entry: &Entry) {
        let before = self.stage();
        let outcome = match self.apply(entry) {
            Ok(()) => Outcome::Stands,
            Err(why) => Outcome::NoEffect(why),
        };
        if outcome == Outcome::Stands && entry.step != Step::Named {
            self.last = Some(entry.id);
        }
        if self.stage() != before {
            self.since_ms = entry.ts_ms;
        }
        self.outcomes.insert(entry.id, outcome);
    }

    fn apply(&mut self, entry: &Entry) -> Result<(), NoEffect> {
        match &entry.step {
            Step::Named => {}
            Step::Undo { .. } => return Err(NoEffect::NotLast),
            _ if self.released => return Err(NoEffect::Released),
            Step::PutIn {
                run,
                machine,
                running,
            } => self.put_in(entry, *run, *machine, *running)?,
            Step::Move {
                run,
                machine,
                running,
            } => {
                let now = self.run(*run)?;
                now.put_in.ok_or(NoEffect::NotPutIn)?;
                now.machine = Some(*machine);
                now.said = said(entry, *running);
                if running.is_some() {
                    now.watched_ms = Some(entry.ts_ms);
                }
            }
            Step::TakeOut { run } => self.in_machine(*run)?.state = RunState::Out,
            Step::StillIn { run } => {
                let now = self.in_machine(*run)?;
                now.watched_ms = Some(entry.ts_ms);
                // Its work is what comes now, no longer the run it was put in.
                now.said = now.said.filter(|said| said.running == Running::Stopped);
            }
            Step::NotDone { run, reason } => {
                let now = self.run(*run)?;
                if now.state != RunState::Waiting {
                    return Err(NoEffect::NotWaiting);
                }
                now.state = RunState::NotDone;
                now.reason = Some(reason.clone());
            }
            Step::Packed if self.packed => return Err(NoEffect::Packed),
            Step::Packed if self.any(RunState::Waiting) => return Err(NoEffect::RunsWaiting),
            Step::Packed => {
                self.packed = true;
                self.handled = true;
                self.all_out();
            }
            Step::Released { reason } => {
                self.released = true;
                for run in self.runs.iter_mut() {
                    if run.state == RunState::Waiting {
                        run.state = RunState::NotDone;
                        run.reason.clone_from(reason);
                    }
                }
                self.all_out();
            }
        }
        Ok(())
    }

    fn put_in(
        &mut self,
        entry: &Entry,
        run: Run,
        machine: Uuid,
        running: Option<Running>,
    ) -> Result<(), NoEffect> {
        if self.packed {
            return Err(NoEffect::Packed);
        }
        let now = self.run(run)?;
        if !matches!(now.state, RunState::Waiting | RunState::NotDone) {
            return Err(NoEffect::AlreadyPutIn);
        }
        *now = RunNow {
            run,
            state: RunState::In,
            machine: Some(machine),
            put_in: Some(PutIn {
                entry: entry.id,
                ms: entry.ts_ms,
            }),
            watched_ms: Some(entry.ts_ms),
            said: said(entry, running),
            reason: None,
        };
        self.handled = true;
        self.take_out_washes_before(run);
        Ok(())
    }

    /// A dry follows the wash of its number; the last one also follows every wash after that (R3).
    fn take_out_washes_before(&mut self, dry: Run) {
        if dry.kind != MachineKind::Dryer {
            return;
        }
        let dries = self.runs.iter().filter(|r| r.run.kind == dry.kind).count() as i64;
        for wash in self.runs.iter_mut() {
            let follows = wash.run.no == dry.no || (dry.no == dries && wash.run.no > dry.no);
            if wash.run.kind == MachineKind::Washer && follows && wash.state == RunState::In {
                wash.state = RunState::Out;
            }
        }
    }

    fn all_out(&mut self) {
        for run in self.runs.iter_mut().filter(|r| r.state == RunState::In) {
            run.state = RunState::Out;
        }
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
    pub(super) fn stage(&self) -> Stage {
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

fn said(entry: &Entry, running: Option<Running>) -> Option<Said> {
    let ms = entry.ts_ms;
    running.map(|running| Said { running, ms })
}
