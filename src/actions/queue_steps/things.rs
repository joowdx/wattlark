//! What a step takes (028 data-model.md "Rules on save"): the things that it names, or what an app from
//! before 028 meant.

use laravel::str::Uuid;

use super::Marking;
use super::checks::{changed, does_not_fit};
use crate::actions::queue_entries::Details;
use crate::models::QueueStep;
use crate::services::order_replay::{At, Piece, QueuePart, QueueSteps, Run, Thing};

/// A thing by the numbers that the items of the order have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedThing {
    Run(Run),
    Item {
        line: i64,
        /// In a package.
        part: Option<i64>,
        piece: i64,
    },
}

/// From which step to which; an app from before 028 says none of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moving {
    pub queue: Option<Uuid>,
    pub from: Option<Uuid>,
    /// None is Ready.
    pub to: Option<Uuid>,
    pub things: Option<Vec<NamedThing>>,
}

/// What a release takes.
pub(super) struct Given {
    pub things: Vec<Thing>,
    /// Some of it is still in the shop.
    pub here: bool,
    pub leaves_some: bool,
}

impl Marking<'_> {
    /// Refused only for what the order never had, when the step waited: the add-on that brought it to the
    /// queue can be voided by now.
    pub(super) fn moved(&self, step: QueueStep, moving: &Moving) -> laravel::Result<Details> {
        let finishes = step == QueueStep::Finished;
        let queues = &self.order.sold.queues;
        let of = |q: &&QueueSteps| moving.queue.map_or(q.original, |id| q.id == id);
        let queue = queues.iter().find(of).ok_or_else(does_not_fit)?;
        let part = self.now.queues.iter().find(|p| p.queue == queue.id);
        if part.is_none() && !self.waited() {
            return Err(does_not_fit());
        }
        // In progress of the first queue has its id.
        let first = if finishes { queue.id } else { queue.first() };
        let from = moving.from.unwrap_or(first);
        let to = (!finishes).then(|| moving.to.unwrap_or(queue.id));
        let step = |id: Uuid| queue.steps.iter().find(|s| s.id == id);
        if step(from).is_none() || to == Some(from) {
            return Err(does_not_fit());
        }
        let name = match to {
            None => queue.name(At::Ready),
            Some(to) => {
                let to = step(to).ok_or_else(does_not_fit)?;
                if to.removed_ms.is_some() && !self.waited() {
                    return Err(changed());
                }
                to.name.clone()
            }
        };
        let pieces = match &moving.things {
            None => part.map_or_else(Vec::new, |part| {
                at_step(part, queue.now(At::Step(from)), queue)
            }),
            Some(named) => {
                let pieces = self.pieces(named)?;
                let is_there = |piece: &Piece| part.is_some_and(|p| p.thing(*piece).is_some());
                let in_queue = pieces.iter().all(is_there);
                if !in_queue && !self.waited() {
                    return Err(does_not_fit());
                }
                pieces
            }
        };
        Ok(Details {
            queue: Some(queue.id),
            from: Some(from),
            to,
            step_name: Some(name),
            things: pieces.into_iter().map(Thing::Piece).collect(),
            ..Details::default()
        })
    }

    /// Without what is out already. A release that finds nothing any more keeps what it was made for.
    pub(super) fn given(&self, named: Option<&[NamedThing]>) -> laravel::Result<Given> {
        let left = self.now.left();
        let named = match named {
            None => left.clone(),
            Some(named) => self.named(named)?,
        };
        let known = self.now.things();
        if !self.waited() && named.iter().any(|thing| !known.contains(thing)) {
            return Err(does_not_fit());
        }
        let leaves_some = left.iter().any(|thing| !named.contains(thing));
        let here: Vec<Thing> = named.iter().filter(|t| left.contains(t)).copied().collect();
        Ok(Given {
            leaves_some,
            here: !here.is_empty(),
            things: if here.is_empty() { named } else { here },
        })
    }

    /// Those of the mark `undoes`, a step of a queue: anything else is taken back as one.
    pub(super) fn taken_back(
        &self,
        undoes: Uuid,
        named: &[NamedThing],
    ) -> laravel::Result<Vec<Thing>> {
        let mark = self.order.entry(undoes).ok_or_else(does_not_fit)?;
        if !is_of_queue(mark.step) {
            return Err(does_not_fit());
        }
        let pieces = self.pieces(named)?;
        let queue = mark.queue_id.unwrap_or(mark.shop_id);
        let part = self.now.queues.iter().find(|p| p.queue == queue);
        let of_mark = |piece: &Piece| match self.order.things_of(undoes) {
            things if things.is_empty() => part.is_some_and(|p| p.thing(*piece).is_some()),
            things => things.contains(&Thing::Piece(*piece)),
        };
        if !self.waited() && !pieces.iter().all(of_mark) {
            return Err(does_not_fit());
        }
        Ok(pieces.into_iter().map(Thing::Piece).collect())
    }

    fn pieces(&self, named: &[NamedThing]) -> laravel::Result<Vec<Piece>> {
        let things = self.named(named)?.into_iter();
        let piece = |thing| match thing {
            Thing::Piece(piece) => Some(piece),
            Thing::Run(_) => None,
        };
        let pieces: Option<Vec<Piece>> = things.map(piece).collect();
        pieces.ok_or_else(does_not_fit)
    }

    /// Each once. A wash or dry that was voided meanwhile is left away when the step waited.
    fn named(&self, named: &[NamedThing]) -> laravel::Result<Vec<Thing>> {
        let mut things = Vec::with_capacity(named.len());
        for name in named {
            match self.thing(name) {
                Some(thing) if things.contains(&thing) => {}
                Some(thing) => things.push(thing),
                None if self.waited() && matches!(name, NamedThing::Run(_)) => {}
                None => return Err(does_not_fit()),
            }
        }
        if things.is_empty() {
            return Err(does_not_fit());
        }
        Ok(things)
    }

    fn thing(&self, named: &NamedThing) -> Option<Thing> {
        let (line, part, no) = match *named {
            NamedThing::Run(run) => return self.now.run(run).map(|_| Thing::Run(run)),
            NamedThing::Item { line, part, piece } => (line, part, piece),
        };
        let item = self.order.item_at(line, part)?;
        (1..=item.quantity)
            .contains(&no)
            .then_some(Thing::Piece(Piece {
                line: item.line_id,
                part: item.part_id,
                no,
            }))
    }
}

pub(super) fn is_of_queue(step: QueueStep) -> bool {
    matches!(step, QueueStep::Started | QueueStep::Finished)
}

/// Everything of `part` at `step` now; all of it when nothing is there, for the replay to say why not.
fn at_step(part: &QueuePart, step: At, queue: &QueueSteps) -> Vec<Piece> {
    let there = part.things.iter().filter(|t| t.released.is_none());
    let there = there.filter(|t| queue.now(t.at) == step);
    let there: Vec<Piece> = there.map(|t| t.piece).collect();
    if there.is_empty() {
        return part.things.iter().map(|t| t.piece).collect();
    }
    there
}
