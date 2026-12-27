//! What its steps have made of an order (014 research R2 to R4). No database: the app works out the
//! same from the same entries, and both are tested over `tests/fixtures/queue_orders.json`.

mod applying;
mod parts;
mod photos;
mod releases;
mod steps_then;
mod things;
mod undoing;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{MachineKind, Others, Running};

pub use releases::{Load, ReleaseNow};
pub use steps_then::{At, OwnStep, QueueSteps};
pub use things::{Addition, Mark, Piece, QueuePart, Sold, Thing, ThingNow};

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
    Started(Mark),
    Finished(Mark),
    Released {
        reason: Option<String>,
        /// None for the whole order, from before 028.
        things: Option<Vec<Thing>>,
    },
    Named,
    Undo {
        undoes: Uuid,
        /// Only these of the mark; None for all of it.
        things: Option<Vec<Thing>>,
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
    /// Nothing of it was sold for that queue.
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
    /// The release that took it.
    pub released: Option<Uuid>,
}

/// How far the laundry of an order is.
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
    /// One for each queue that it has something for, in the order of the queues (028 research R5).
    pub queues: Vec<QueuePart>,
    /// Those that stand, the first one made first.
    pub releases: Vec<ReleaseNow>,
    /// The lowest of all its parts.
    pub stage: Stage,
    pub since_ms: i64,
    /// Washes first, by number.
    pub runs: Vec<RunNow>,
    /// A run was put in, the order was packed or something left its first step, and that was not taken back.
    pub handled: bool,
    /// Without what was taken back. The last one of a run is where it is or was last.
    pub stays: Vec<Stay>,
    /// Without what was taken back.
    pub said: Vec<Said>,
    /// What came of each entry, in the order they were made.
    pub outcomes: Vec<(Uuid, Outcome)>,
}

impl OrderNow {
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

pub fn replay(sold: &Sold, added: &[Addition], entries: &[Entry]) -> OrderNow {
    undoing::replay(sold, added, &in_order(entries))
}
