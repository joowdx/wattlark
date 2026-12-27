//! What the queue says of a period: the runs put in a machine, those that waited and those not done.

use laravel::db;
use laravel::str::Uuid;

use crate::actions::reconciliations::{Inputs, NotDoneIn, RunIn, WaitIn};
use crate::models::{LaterPayment, Order, Payment, QueueEntry, QueueStep, SaleState, VoidHistory};
use crate::services::order_replay::{Outcome, RunNow, RunState};
use crate::services::order_states::{self, OrderState};

/// Reads into `inputs` the runs of `shop` first put in a machine or left undone from `from_ms` to
/// `to_ms`, and how long those sold before the end waited.
pub async fn read(
    inputs: &mut Inputs,
    shop: Uuid,
    from_ms: i64,
    to_ms: i64,
) -> laravel::Result<()> {
    let states = order_states::of(orders(shop, from_ms, to_ms).await?).await?;
    let sales: Vec<Uuid> = states.iter().map(|o| o.sale.id).collect();
    let voids = VoidHistory::of(&sales).await?;
    let paid = LaterPayment::counted(sales).await?;
    let none = VoidHistory::default();
    let asked = from_ms..to_ms;
    for order in &states {
        let history = voids.get(&order.sale.id).unwrap_or(&none);
        let owed = order.sale.payment == Payment::Later && !paid.contains_key(&order.sale.id);
        for run in &order.now.runs {
            inputs
                .runs
                .extend(put_in(order, run, history, owed).filter(|r| asked.contains(&r.ts_ms)));
            if history.state() == SaleState::Voided {
                continue;
            }
            let left = not_done(order, run);
            inputs.waits.push(WaitIn {
                kind: run.run.kind,
                sold_ms: order.sale.ts_ms,
                until_ms: run
                    .put_in
                    .map(|p| p.ms)
                    .or(left.as_ref().map(|left| left.ts_ms)),
            });
            inputs
                .not_done
                .extend(left.filter(|left| asked.contains(&left.ts_ms)));
        }
    }
    Ok(())
}

/// Those with a run put in or given up in that time, and those sold before its end and not
/// released by then.
async fn orders(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<Order>> {
    db::query!(
        "SELECT o.* FROM orders o JOIN sales s ON s.id = o.sale_id
         WHERE o.shop_id = {shop} AND (
             EXISTS (SELECT 1 FROM queue_entries e
                     WHERE e.order_id = o.id AND e.step IN ('put_in', 'not_done', 'released')
                       AND e.ts_ms >= {from_ms} AND e.ts_ms < {to_ms})
             OR (s.ts_ms < {to_ms} AND (
                 NOT EXISTS (SELECT 1 FROM queue_entries e
                             WHERE e.order_id = o.id AND e.step = 'released'
                               AND e.leaves_some = 0 AND e.ts_ms < {to_ms})
                 OR EXISTS (SELECT 1 FROM queue_entries e
                            WHERE e.order_id = o.id AND e.step = 'undo'))))
         ORDER BY s.ts_ms, o.id"
    )
    .select_as()
    .await
}

fn put_in(
    order: &OrderState,
    run: &RunNow,
    history: &VoidHistory,
    owed: bool,
) -> impl Iterator<Item = RunIn> {
    let entry = |id| order.entries.iter().find(|e| e.id == id);
    run.put_in
        .and_then(|put_in| {
            Some(RunIn {
                order_id: order.order.id,
                number: order.order.number,
                machine_id: run.machine?,
                ts_ms: put_in.ms,
                put_in_by: entry(put_in.entry)?.user_id,
                item_name: order.item(run.run)?.to_owned(),
                state: history.state(),
                approved_ms: history.approved_ms(),
                owed,
            })
        })
        .into_iter()
}

/// When `run` was given up and by whom: said so, or it was released without that.
fn not_done(order: &OrderState, run: &RunNow) -> Option<NotDoneIn> {
    if run.state != RunState::NotDone {
        return None;
    }
    let said = order.entries.iter().rev().find(|e| {
        e.step == QueueStep::NotDone
            && (e.run_kind, e.run_no) == (Some(run.run.kind), Some(run.run.no))
            && order.now.outcome(e.id) == Some(Outcome::Stands)
    });
    let entry: &QueueEntry = said.or_else(|| order.entry(run.released?))?;
    Some(NotDoneIn {
        order_id: order.order.id,
        number: order.order.number,
        kind: run.run.kind,
        reason: run.reason.clone().unwrap_or_default(),
        by: entry.user_id,
        ts_ms: entry.ts_ms,
    })
}
