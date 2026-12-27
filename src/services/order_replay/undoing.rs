//! What an undo takes back (014 research R4, 028 research R6).

use std::collections::HashMap;

use laravel::str::Uuid;

use super::applying::Replay;
use super::{Addition, Entry, NoEffect, OrderNow, Outcome, Piece, Sold, Step, Thing};

/// An entry that counts, but for the things that were taken back.
pub(super) struct Standing<'a> {
    pub entry: &'a Entry,
    pub without: Vec<Piece>,
}

pub(super) fn replay(sold: &Sold, added: &[Addition], sorted: &[&Entry]) -> OrderNow {
    let mut standing: Vec<Standing> = Vec::new();
    let mut undos = HashMap::new();
    for entry in sorted {
        let Step::Undo { undoes, things } = &entry.step else {
            standing.push(Standing {
                entry,
                without: Vec::new(),
            });
            continue;
        };
        let undone = take_back(sold, added, &mut standing, *undoes, things.as_deref());
        let outcome = match undone {
            true => Outcome::Stands,
            false => Outcome::NoEffect(NoEffect::NotLast),
        };
        undos.insert(entry.id, outcome);
    }
    let mut replayed = Replay::of(sold, added, &standing);
    replayed.finish();
    let outcome = |id| {
        let found = undos.get(&id).or_else(|| replayed.outcomes.get(&id));
        *found.unwrap_or(&Outcome::TakenBack)
    };
    OrderNow {
        outcomes: sorted.iter().map(|e| (e.id, outcome(e.id))).collect(),
        stage: replayed.stage(),
        laundry: replayed.laundry,
        queues: replayed.queues,
        releases: replayed.releases,
        since_ms: replayed.since_ms,
        handled: replayed.handled,
        stays: replayed.stays,
        said: replayed.said,
        runs: replayed.runs,
    }
}

/// Takes the submission of `undoes` back, or only what it did to `things`: a release that stands, or
/// what is the last step of the laundry or of a thing in the shop. False when it is none of these.
fn take_back(
    sold: &Sold,
    added: &[Addition],
    standing: &mut Vec<Standing>,
    undoes: Uuid,
    things: Option<&[Thing]>,
) -> bool {
    let now = Replay::of(sold, added, standing);
    let submission = |id: Uuid| {
        let found = standing.iter().find(|s| s.entry.id == id);
        found.map(|s| s.entry.submission.clone())
    };
    let Some(named) = submission(undoes) else {
        return false;
    };
    let is_named = |id: Uuid| submission(id).as_ref() == Some(&named);
    if now.releases.iter().any(|r| is_named(r.entry)) {
        standing.retain(|s| s.entry.submission != named);
        return true;
    }
    let laundry = now.laundry.as_ref().and_then(|l| l.undoes_next);
    let laundry = things.is_none() && laundry.is_some_and(is_named);
    let last = now.queues.iter().flat_map(|part| part.here());
    let last = last.filter(|t| t.last.is_some_and(is_named));
    let last = last.map(|t| t.piece);
    let last: Vec<Piece> = last
        .filter(|piece| things.is_none_or(|of| of.contains(&Thing::Piece(*piece))))
        .collect();
    if !laundry && last.is_empty() {
        return false;
    }
    standing.retain_mut(|s| {
        if s.entry.submission != named {
            return true;
        }
        let (Step::Started(mark) | Step::Finished(mark)) = &s.entry.step else {
            return things.is_some();
        };
        s.without.extend(&last);
        let moved = now.moved.get(&s.entry.id);
        let left = |of: &[Piece]| of.iter().any(|piece| !s.without.contains(piece));
        match (&mark.things, things) {
            (Some(of), Some(_)) => left(of),
            _ => moved.is_some_and(|of| left(of)),
        }
    });
    true
}

impl<'a> Replay<'a> {
    /// Applies what stands, and between that what was `added`, in the order of their times.
    fn of(sold: &'a Sold, added: &'a [Addition], standing: &[Standing]) -> Self {
        let mut replay = Self::new(sold, added);
        let mut added: Vec<&Addition> = added.iter().collect();
        added.sort_by_key(|a| a.ms);
        let mut added = added.into_iter().peekable();
        for entry in standing {
            while let Some(more) = added.next_if(|a| a.ms < entry.entry.ts_ms) {
                replay.at(more.ms, |r| r.add(more));
            }
            replay.take(entry);
        }
        added.for_each(|more| replay.at(more.ms, |r| r.add(more)));
        replay
    }
}
