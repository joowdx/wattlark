//! What was sold as the replay reads it: which single items are followed, and what was added to them.

use std::collections::HashMap;

use laravel::str::Uuid;

use super::AddedSale;
use crate::models::{EntryThing, MachineKind, OwnQueue, Sale, SoldItem};
use crate::services::order_replay::{Addition, OwnStep, Piece, QueueSteps, Run, Sold, Thing};

pub(super) fn steps_of(queues: Vec<OwnQueue>) -> Vec<QueueSteps> {
    let steps = |OwnQueue { queue, steps }: OwnQueue| QueueSteps {
        id: queue.id,
        original: queue.id == queue.shop_id,
        steps: steps
            .into_iter()
            .map(|step| OwnStep {
                id: step.id,
                name: step.name,
                place: step.place,
                removed_ms: step.removed_ms,
                before: step.before_id,
            })
            .collect(),
    };
    queues.into_iter().map(steps).collect()
}

/// What the first `sale` sold: what was added later comes beside it.
pub(super) fn sold(bought: &[SoldItem], sale: &Sale, queues: Vec<QueueSteps>) -> Sold {
    let first: Vec<&SoldItem> = bought.iter().filter(|i| i.sale_id == sale.id).collect();
    let count = |kind| {
        let of_kind = first.iter().filter(|i| i.kind.machine() == Some(kind));
        of_kind.map(|i| i.quantity).sum()
    };
    let mut with: HashMap<Piece, Vec<Uuid>> = HashMap::new();
    for add_on in first.iter().filter(|i| i.taken_with.is_some()) {
        if let (Some(piece), Some(queue)) = (single(add_on, bought), add_on.queue_id) {
            with.entry(piece).or_default().push(queue);
        }
    }
    let items = first.iter().filter(|i| i.taken_with.is_none());
    let pieces = items.flat_map(|item| (1..=item.quantity).map(move |no| (*item, piece(item, no))));
    let things = pieces.filter_map(|(item, piece)| {
        let mut queues: Vec<Uuid> = item.queue_id.into_iter().collect();
        for queue in with.remove(&piece).unwrap_or_default() {
            if !queues.contains(&queue) {
                queues.push(queue);
            }
        }
        (!queues.is_empty()).then_some((piece, queues))
    });
    Sold {
        things: things.collect(),
        washes: count(MachineKind::Washer),
        dries: count(MachineKind::Dryer),
        ms: sale.ts_ms,
        queues,
    }
}

/// What of `added` the replay of the order counts, one for each add-on.
pub(super) fn additions(
    voided_ms: Option<i64>,
    added: &[AddedSale],
    bought: &[SoldItem],
) -> Vec<Addition> {
    let counted: HashMap<Uuid, i64> = added
        .iter()
        .filter(|a| a.counts(voided_ms))
        .map(|a| (a.sale.id, a.sale.ts_ms))
        .collect();
    let runs = runs(bought);
    let add_ons = bought.iter().zip(&runs);
    let addition = |(add_on, own): (&SoldItem, &Vec<Run>)| {
        let ms = *counted.get(&add_on.sale_id)?;
        let to = single(add_on, bought)?;
        let of_line = |i: &&SoldItem| i.taken_with.is_none() && i.line_id == add_on.line_id;
        let at = |item: &SoldItem, no: i64| {
            let of = bought.iter().position(|i| std::ptr::eq(i, item))?;
            runs[of].get(no as usize - 1).copied()
        };
        let item = bought.iter().find(of_line)?;
        // Without a queue of its own there is more to do for what it was added to.
        let followed = bought.iter().filter(of_line).find(|i| i.queue_id.is_some());
        let (to, run, queue) = match (add_on.queue_id, followed) {
            (Some(own), _) => (Thing::Piece(to), at(item, to.no), Some(own)),
            (None, Some(item)) => {
                let no = first_in(item, add_on.taken_with.as_ref()?.piece);
                (Thing::Piece(piece(item, no)), at(item, no), item.queue_id)
            }
            (None, None) => {
                let run = at(item, to.no);
                (run.map_or(Thing::Piece(to), Thing::Run), None, None)
            }
        };
        Some(Addition {
            ms,
            to,
            run,
            queues: queue.into_iter().collect(),
            runs: own.clone(),
        })
    };
    add_ons.filter_map(addition).collect()
}

/// What is added to when it is number `piece` of line `line_no` of the first `sale`: the single item that
/// is followed, or else the wash or dry.
pub(super) fn added_to(bought: &[SoldItem], sale: Uuid, line_no: i64, piece: i64) -> Option<Thing> {
    let of_line =
        |i: &SoldItem| i.taken_with.is_none() && (i.sale_id, i.line_no) == (sale, line_no);
    let first = bought.iter().position(of_line)?;
    let followed = bought
        .iter()
        .position(|i| of_line(i) && i.queue_id.is_some());
    let at = followed.unwrap_or(first);
    let (item, no) = (&bought[at], first_in(&bought[at], piece));
    let run = runs(bought)[at].get(no as usize - 1).copied();
    Some(run.map_or(Thing::Piece(self::piece(item, no)), Thing::Run))
}

/// The washes or dries that each of `bought` is; none for something else.
fn runs(bought: &[SoldItem]) -> Vec<Vec<Run>> {
    let mut count: HashMap<MachineKind, i64> = HashMap::new();
    let numbered = bought.iter().map(|item| {
        let Some(kind) = item.kind.machine() else {
            return Vec::new();
        };
        let last = count.entry(kind).or_default();
        let from = *last + 1;
        *last += item.quantity;
        (from..=*last).map(|no| Run { kind, no }).collect()
    });
    numbered.collect()
}

/// The single item that `add_on` was taken with. One taken with a package is with the first single item
/// in that package.
fn single(add_on: &SoldItem, bought: &[SoldItem]) -> Option<Piece> {
    let with = add_on.taken_with.as_ref()?.piece;
    let mut items = bought.iter().filter(|i| i.taken_with.is_none());
    let item = items.find(|i| i.line_id == add_on.line_id)?;
    Some(piece(item, first_in(item, with)))
}

/// The first single item of `item` in package number `with` of its line.
fn first_in(item: &SoldItem, with: i64) -> i64 {
    let packages = item.package.as_ref().map(|p| item.quantity / p.quantity);
    (with - 1) * packages.unwrap_or(1) + 1
}

/// None for a row that names nothing, which the database refuses.
pub fn thing_of(row: &EntryThing) -> Option<Thing> {
    if let (Some(kind), Some(no)) = (row.run_kind, row.run_no) {
        return Some(Thing::Run(Run { kind, no }));
    }
    Some(Thing::Piece(Piece {
        line: row.sale_line_id?,
        part: row.sale_part_id,
        no: row.piece?,
    }))
}

pub(super) fn piece(item: &SoldItem, no: i64) -> Piece {
    Piece {
        line: item.line_id,
        part: item.part_id,
        no,
    }
}
