//! What a customer can take home by itself, and how far each is in the queues it is in (028).

use laravel::str::Uuid;

use super::{At, QueueSteps, Run};

/// One single item of a line, or of a part of the package that the line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub line: Uuid,
    pub part: Option<Uuid>,
    /// From 1.
    pub no: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    Run(Run),
    Piece(Piece),
}

/// What was sold, and the queues of the shop. When it was sold is `ms`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sold {
    pub washes: i64,
    pub dries: i64,
    /// Those with a queue, each with the queues it was in from the start.
    pub things: Vec<(Piece, Vec<Uuid>)>,
    pub queues: Vec<QueueSteps>,
    pub ms: i64,
}

/// What was added to a single item later and still stands (024 research R7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition {
    pub ms: i64,
    /// What it was added to.
    pub to: Thing,
    /// The wash or dry that `to` is, when that is a single item: it can be out by itself.
    pub run: Option<Run>,
    /// Its own queue; without one, that of what it was added to.
    pub queues: Vec<Uuid>,
    /// The washes and dries that it is.
    pub runs: Vec<Run>,
}

/// A step of one queue. All is None from before 028: the first queue, and everything in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub queue: Option<Uuid>,
    pub from: Option<Uuid>,
    pub to: Option<Uuid>,
    /// Of the step it goes to, as it was then.
    pub name: Option<String>,
    pub things: Option<Vec<Piece>>,
}

/// Where a thing is, and the mark that brought it there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Place {
    pub at: At,
    pub name: Option<String>,
    pub by: Option<Uuid>,
}

/// A thing in one queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThingNow {
    pub piece: Piece,
    /// Where it is, or was when it was released.
    pub at: At,
    /// The name of that step when it was marked.
    pub name: String,
    /// At the first step of the queue.
    pub is_first: bool,
    pub since_ms: i64,
    /// The mark that brought it there.
    pub by: Option<Uuid>,
    /// Its last mark, which an undo takes back; None when it is out.
    pub undoes_next: Option<Uuid>,
    /// The release that took it.
    pub released: Option<Uuid>,
    pub(super) place: Place,
    pub(super) last: Option<Uuid>,
    /// Its last mark was one without things.
    pub(super) whole: bool,
    /// Where it was before Ready.
    pub(super) before: Option<Place>,
}

impl ThingNow {
    pub(super) fn new(piece: Piece, first: Uuid, since_ms: i64) -> Self {
        let at = At::Step(first);
        Self {
            piece,
            at,
            name: String::new(),
            is_first: true,
            since_ms,
            by: None,
            undoes_next: None,
            released: None,
            place: Place {
                at,
                name: None,
                by: None,
            },
            last: None,
            whole: false,
            before: None,
        }
    }

    pub(super) fn is_here(&self) -> bool {
        self.released.is_none()
    }

    pub(super) fn goes_to(&mut self, place: Place, ms: i64, whole: bool) {
        self.last = place.by;
        self.whole = whole;
        self.since_ms = ms;
        self.before = Some(std::mem::replace(&mut self.place, place));
    }

    /// Back from Ready to where it was before.
    pub(super) fn goes_back(&mut self, ms: i64) {
        if let Some(before) = self.before.take() {
            self.place = before;
            self.since_ms = ms;
        }
    }

    /// As it is read at the end, with the steps of now.
    pub(super) fn finish(&mut self, queue: &QueueSteps) {
        let at = queue.now(self.place.at);
        let kept = self.place.name.take().filter(|_| at == self.place.at);
        self.name = kept.unwrap_or_else(|| queue.name(at));
        self.at = at;
        self.is_first = at == At::Step(queue.first());
        self.by = self.place.by;
        self.undoes_next = self.last.filter(|_| self.is_here());
    }
}

/// The things of an order in one queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuePart {
    pub queue: Uuid,
    /// The lowest step of those in the shop; None once all are out.
    pub at: Option<At>,
    pub since_ms: i64,
    pub things: Vec<ThingNow>,
}

impl QueuePart {
    pub(super) fn here(&self) -> impl Iterator<Item = &ThingNow> {
        self.things.iter().filter(|t| t.is_here())
    }

    pub fn thing(&self, piece: Piece) -> Option<&ThingNow> {
        self.things.iter().find(|t| t.piece == piece)
    }
}
