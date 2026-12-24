//! What two tablets without a connection left for the owner to look at (014 research R7, R11): steps
//! that changed nothing, and orders paid twice.

use laravel::db;
use laravel::str::Uuid;

use crate::models::{LaterPayment, Order, Payments, QueueEntry, QueueStep};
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
    PaidTwice(LaterPayment),
}

/// Those of the orders in the queue of `shop` or released since `from_ms`, sold first at the front.
pub async fn of(shop: Uuid, from_ms: i64) -> laravel::Result<Vec<ToCheck>> {
    // A step marked online fits, so only one that arrived late leaves a step without effect.
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o JOIN sales s ON s.id = o.sale_id
         WHERE o.shop_id = {shop} AND (
             EXISTS (SELECT 1 FROM queue_entries e
                     WHERE e.order_id = o.id AND (e.arrived_ms > e.ts_ms OR NOT e.time_certain))
             OR (SELECT COUNT(*) FROM later_payments p WHERE p.sale_id = o.sale_id) > 1)
           AND (EXISTS (SELECT 1 FROM queue_entries e
                        WHERE e.order_id = o.id
                          AND (e.step = 'undo' OR (e.step = 'released' AND e.ts_ms >= {from_ms})))
             OR NOT EXISTS (SELECT 1 FROM queue_entries e
                            WHERE e.order_id = o.id AND e.step = 'released'))
         ORDER BY s.ts_ms, o.id"
    )
    .select_as()
    .await?;
    let mut states = order_states::of(orders).await?;
    states.retain(|o| match o.release() {
        Some(release) => release.ts_ms >= from_ms,
        None => o.left_ms().is_none(),
    });
    let mut payments = Payments::of(states.iter().map(|o| o.order.sale_id)).await?;
    let mut found = Vec::new();
    for state in states {
        let paid = payments.remove(&state.order.sale_id).unwrap_or_default();
        let twice = paid.counted_of_several().cloned().map(What::PaidTwice);
        let what: Vec<What> = steps(&state).into_iter().chain(twice).collect();
        let order = state.order;
        found.extend(what.into_iter().map(|what| ToCheck {
            order: order.clone(),
            what,
        }));
    }
    Ok(found)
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
        match (again, state.release()) {
            (Some((run, _)), _) if twice.contains(&run) => {}
            (Some((run, what)), _) => {
                twice.push(run);
                found.push(what);
            }
            (None, Some(release)) if entry.step == QueueStep::Released => {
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
