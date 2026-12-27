//! What two tablets without a connection left for the owner to look at (014 research R7, R11): steps
//! that changed nothing, orders paid twice, and what was added too late (024 research R8).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::actions::sale_photos::name_of_taken_with;
use crate::models::{
    AdditionReason, LaterPayment, Order, Payments, QueueEntry, QueueStep, SoldItem,
};
use crate::services::order_replay::{NoEffect, Outcome, Run};
use crate::services::order_states::{self, OrderState};

pub struct ToCheck {
    pub order: Order,
    pub what: What,
}

/// Each with the step or the payment that counts.
pub enum What {
    PutInTwice {
        run: Run,
        /// The order has other runs of its kind.
        numbered: bool,
        counts: QueueEntry,
    },
    ReleasedTwice(QueueEntry),
    LateStep,
    PaidTwice {
        payment: LaterPayment,
        /// For all the sales that it paid.
        amount_minor: i64,
    },
    AddedAfterRelease,
    AddedAfterVoid,
    /// Something of which the single item `with` can have only one.
    AddedTwice {
        item: String,
        with: String,
    },
}

/// Those of the orders in the queue of `shop` or released since `from_ms`, sold first at the front.
pub async fn of(shop: Uuid, from_ms: i64) -> laravel::Result<Vec<ToCheck>> {
    // A step marked online fits, so only one that arrived late leaves a step without effect. An
    // addition with a reason is looked for whenever its order left.
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o JOIN sales s ON s.id = o.sale_id
         WHERE o.shop_id = {shop} AND (EXISTS (
             SELECT 1 FROM order_additions a JOIN sales t ON t.id = a.sale_id
             WHERE a.order_id = o.id AND a.reason IS NOT NULL AND t.arrived_ms >= {from_ms})
           OR (EXISTS (SELECT 1 FROM queue_entries e
                     WHERE e.order_id = o.id AND (e.arrived_ms > e.ts_ms OR NOT e.time_certain))
             OR EXISTS (SELECT 1 FROM later_payments p
                        WHERE p.sale_id = o.sale_id
                           OR p.sale_id IN (SELECT a.sale_id FROM order_additions a
                                            WHERE a.order_id = o.id)
                        GROUP BY p.sale_id HAVING COUNT(*) > 1))
           AND (EXISTS (SELECT 1 FROM queue_entries e
                        WHERE e.order_id = o.id
                          AND (e.step = 'undo' OR (e.step = 'released' AND e.ts_ms >= {from_ms})))
             OR NOT EXISTS (SELECT 1 FROM queue_entries e
                            WHERE e.order_id = o.id AND e.step = 'released'
                              AND e.leaves_some = 0)))
         ORDER BY s.ts_ms, o.id"
    )
    .select_as()
    .await?;
    let states = order_states::of(orders).await?;
    let payments = Payments::of(states.iter().flat_map(sales)).await?;
    let mut found = Vec::new();
    for state in states {
        let seen = match state.release() {
            Some(release) => release.ts_ms >= from_ms,
            None => state.left_ms().is_none(),
        };
        let mut what = Vec::new();
        if seen {
            what.extend(steps(&state));
            what.extend(paid_twice(&state, &payments));
        }
        what.extend(added(&state, from_ms));
        let order = state.order;
        found.extend(what.into_iter().map(|what| ToCheck {
            order: order.clone(),
            what,
        }));
    }
    Ok(found)
}

fn sales(state: &OrderState) -> impl Iterator<Item = Uuid> {
    let added = state.added.iter().map(|a| a.sale.id);
    std::iter::once(state.sale.id).chain(added)
}

/// One for each payment that counts beside another, however many of the order's sales it paid.
fn paid_twice(state: &OrderState, payments: &HashMap<Uuid, Payments>) -> Vec<What> {
    let of_order: Vec<&Payments> = sales(state).filter_map(|id| payments.get(&id)).collect();
    let mut told = HashSet::new();
    let mut found = Vec::new();
    for counts in of_order.iter().filter_map(|p| p.counted_of_several()) {
        let whole = counts.undone_by();
        if told.insert(whole) {
            let rows = of_order.iter().flat_map(|p| &p.0).map(|(row, _)| row);
            let rows = rows.filter(|row| row.undone_by() == whole);
            found.push(What::PaidTwice {
                payment: counts.clone(),
                amount_minor: rows.map(|row| row.amount_minor).sum(),
            });
        }
    }
    found
}

/// What arrived since `from_ms` after the order changed, until it is voided.
fn added(state: &OrderState, from_ms: i64) -> Vec<What> {
    let mut found = Vec::new();
    for addition in &state.added {
        if addition.voided_ms.is_some() || addition.sale.arrived_ms < from_ms {
            continue;
        }
        match addition.reason {
            None => {}
            Some(AdditionReason::Released) => found.push(What::AddedAfterRelease),
            Some(AdditionReason::Voided) => found.push(What::AddedAfterVoid),
            Some(AdditionReason::Repeated) => found.extend(added_twice(state, addition.sale.id)),
        }
    }
    found
}

/// What `sale` added to a single item that had one already.
fn added_twice(state: &OrderState, sale: Uuid) -> impl Iterator<Item = What> {
    let single = |item: &SoldItem| {
        let piece = item.taken_with.as_ref()?.piece;
        Some((item.line_id, piece, item.item_id))
    };
    let of_sale = state.bought.iter().filter(move |i| i.sale_id == sale);
    let twice = of_sale.filter(move |added| {
        let same = |i: &&SoldItem| i.sale_id != sale && single(i) == single(added);
        single(added).is_some() && state.bought.iter().any(|i| same(&i))
    });
    twice.filter_map(|added| {
        Some(What::AddedTwice {
            item: added.name.clone(),
            with: name_of_taken_with(&state.bought, added)?,
        })
    })
}

/// One for each run put in twice, one for a second release, and one for all other steps.
fn steps(state: &OrderState) -> Vec<What> {
    let mut twice: Vec<Run> = Vec::new();
    let mut found = Vec::new();
    let (mut released, mut late) = (false, false);
    for entry in &state.entries {
        let Some(Outcome::NoEffect(why)) = state.now.outcome(entry.id) else {
            continue;
        };
        let again = (entry.step == QueueStep::PutIn && why == NoEffect::AlreadyPutIn)
            .then(|| put_in_twice(state, entry))
            .flatten();
        match (again, released_before(state, entry)) {
            (Some((run, _)), _) if twice.contains(&run) => {}
            (Some((run, what)), _) => {
                twice.push(run);
                found.push(what);
            }
            (None, Some(release)) => {
                if !std::mem::replace(&mut released, true) {
                    found.push(What::ReleasedTwice(release.clone()));
                }
            }
            _ => late = true,
        }
    }
    found.extend(late.then_some(What::LateStep));
    found
}

/// The release that took what `entry` releases once more.
fn released_before<'a>(state: &'a OrderState, entry: &QueueEntry) -> Option<&'a QueueEntry> {
    if entry.step != QueueStep::Released {
        return None;
    }
    let again = state.things_of(entry.id);
    let mut releases = state.now.releases.iter().rev();
    let took = releases.find(|r| again.is_empty() || r.things.iter().any(|t| again.contains(t)));
    state.entry(took?.entry).or_else(|| state.release())
}

fn put_in_twice(state: &OrderState, entry: &QueueEntry) -> Option<(Run, What)> {
    let run = entry.run()?;
    let first = state.now.run(run)?.put_in?.entry;
    let counts = state.entries.iter().find(|e| e.id == first)?.clone();
    let of_kind = state.now.runs.iter().filter(|r| r.run.kind == run.kind);
    let numbered = of_kind.count() > 1;
    Some((
        run,
        What::PutInTwice {
            run,
            numbered,
            counts,
        },
    ))
}
