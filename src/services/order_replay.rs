//! What its steps have made of an order (014 research R2 to R4). No database: the app works out the
//! same from the same entries, and both are tested over `tests/fixtures/queue_orders.json`.

mod applying;
mod photos;
mod services;

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{MachineKind, Others, Running};
use applying::Replay;

pub use photos::OrderPart;

/// One wash or one dry of an order, by its number among those sold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Run {
    pub kind: MachineKind,
    pub no: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    PutIn {
        run: Run,
        machine: Uuid,
        /// What was said about the machine, when it ran.
        running: Option<Running>,
        others: Option<Others>,
    },
    Move {
        run: Run,
        machine: Uuid,
        running: Option<Running>,
        others: Option<Others>,
    },
    TakeOut {
        run: Run,
    },
    StillIn {
        run: Run,
    },
    NotDone {
        run: Run,
        reason: String,
    },
    Packed,
    /// The tracked services of the order, together (021 research R14).
    Started,
    Finished,
    Released {
        reason: Option<String>,
    },
    Named,
    Undo {
        undoes: Uuid,
    },
}

/// A step as it was saved. Entries of one submission are taken back together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: Uuid,
    pub submission: String,
    pub position: i64,
    pub step: Step,
    pub ts_ms: i64,
    pub arrived_ms: i64,
}

/// What was sold: how many washes and dries, whether a tracked service, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sold {
    pub washes: i64,
    pub dries: i64,
    pub tracked: bool,
    pub ms: i64,
}

/// What was added to the order later and still stands (024 research R7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Addition {
    pub ms: i64,
    /// The add-on, or the single item it was taken with, is a tracked service.
    pub tracked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Waiting,
    In,
    Out,
    NotDone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    ToWash,
    Washing,
    ToDry,
    Drying,
    ToFold,
    ToDo,
    InProgress,
    Ready,
    Released,
}

/// Why a step changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoEffect {
    AlreadyPutIn,
    NotPutIn,
    NotInMachine,
    NotWaiting,
    RunsWaiting,
    Packed,
    Released,
    NotLast,
    NoSuchRun,
    /// No tracked service was sold.
    NoService,
    AlreadyStarted,
    NotStarted,
    AlreadyFinished,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "outcome", content = "why", rename_all = "snake_case")]
pub enum Outcome {
    Stands,
    TakenBack,
    NoEffect(NoEffect),
}

/// The step that first put a run in a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PutIn {
    pub entry: Uuid,
    pub ms: i64,
}

/// The time that a run was in one machine (017 research R4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stay {
    pub run: Run,
    pub machine: Uuid,
    /// When it went in, and not when it was moved back.
    pub ms: i64,
    pub arrived_ms: i64,
    /// What was said of the machine then, when it ran.
    pub running: Option<Running>,
    /// With clothes that were in it already.
    pub joins: bool,
    /// When it was said to be still in it.
    pub still_in: Vec<i64>,
    /// From when until when it was in there: more than once when it was moved away and back.
    pub inside: Vec<(i64, Option<i64>)>,
}

/// What a step said by itself of a machine that ran (017 research R4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub machine: Uuid,
    pub ms: i64,
    pub arrived_ms: i64,
    pub running: Running,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunNow {
    pub run: Run,
    pub state: RunState,
    pub machine: Option<Uuid>,
    pub put_in: Option<PutIn>,
    pub reason: Option<String>,
}

/// How far the laundry or the services of an order are (021 research R13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartNow {
    pub stage: Stage,
    pub since_ms: i64,
    /// Its last step that did something; the submission of it is what an undo takes back.
    pub undoes_next: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderNow {
    /// None when no wash and no dry was sold.
    pub laundry: Option<PartNow>,
    /// None when no tracked service was sold.
    pub services: Option<PartNow>,
    /// That of the laundry while it has something to do, else that of the services.
    pub stage: Stage,
    pub since_ms: i64,
    /// Washes first, by number.
    pub runs: Vec<RunNow>,
    /// A run was put in, or the order was packed or its services started, and that was not taken back.
    pub handled: bool,
    /// Without what was taken back. The last one of a run is where it is or was last.
    pub stays: Vec<Stay>,
    /// Without what was taken back.
    pub said: Vec<Said>,
    /// What came of each entry, in the order they were made.
    pub outcomes: Vec<(Uuid, Outcome)>,
}

impl OrderNow {
    pub fn parts(&self) -> impl Iterator<Item = &PartNow> {
        self.laundry.iter().chain(&self.services)
    }

    pub fn outcome(&self, entry: Uuid) -> Option<Outcome> {
        let (_, outcome) = self.outcomes.iter().find(|(id, _)| *id == entry)?;
        Some(*outcome)
    }

    pub fn run(&self, run: Run) -> Option<&RunNow> {
        self.runs.iter().find(|r| r.run == run)
    }
}

/// The entries in the order they were made, however late a tablet sent them.
pub fn in_order(entries: &[Entry]) -> Vec<&Entry> {
    let mut sorted: Vec<_> = entries.iter().collect();
    sorted.sort_by_key(|e| (e.ts_ms, e.arrived_ms, &e.submission, e.position));
    sorted
}

pub fn replay(sold: Sold, added: &[Addition], entries: &[Entry]) -> OrderNow {
    let sorted = in_order(entries);
    let mut standing: Vec<&Entry> = Vec::new();
    let mut undos = HashMap::new();
    for entry in &sorted {
        let Step::Undo { undoes } = entry.step else {
            standing.push(entry);
            continue;
        };
        let last = Replay::of(sold, added, &standing).undoes_next();
        let submission = |id| standing.iter().find(|e| e.id == id).map(|e| &e.submission);
        let named = submission(undoes);
        if named.is_some() && last.into_iter().flatten().any(|id| submission(id) == named) {
            let named = named.cloned();
            standing.retain(|e| Some(&e.submission) != named.as_ref());
            undos.insert(entry.id, Outcome::Stands);
        } else {
            undos.insert(entry.id, Outcome::NoEffect(NoEffect::NotLast));
        }
    }
    let replayed = Replay::of(sold, added, &standing);
    let outcome = |id| {
        let found = undos.get(&id).or_else(|| replayed.outcomes.get(&id));
        *found.unwrap_or(&Outcome::TakenBack)
    };
    OrderNow {
        outcomes: sorted.iter().map(|e| (e.id, outcome(e.id))).collect(),
        stage: replayed.stage(),
        laundry: replayed.laundry,
        services: replayed.services,
        since_ms: replayed.since_ms,
        handled: replayed.handled,
        stays: replayed.stays,
        said: replayed.said,
        runs: replayed.runs,
    }
}
