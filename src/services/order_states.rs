//! What each order sold and what its steps have made of it, from the database.

mod additions;
mod loading;
mod things;

use std::collections::HashMap;

use laravel::db;
use laravel::str::Uuid;

use crate::models::{
    EntryThing, MachineKind, Order, QueueEntry, QueueStep, Sale, SaleState, SoldItem,
};
use crate::services::order_replay::{
    self, Addition, Entry, OrderNow, Outcome, Run, RunState, Sold, Stage, Thing,
};

pub use additions::AddedSale;
pub use loading::of;
pub use things::thing_of;

/// A step with what it takes.
#[derive(Clone, Debug)]
pub struct Marked {
    pub entry: QueueEntry,
    /// None from before 028, and for a step that takes nothing by itself.
    pub things: Vec<EntryThing>,
}

pub struct OrderState {
    pub order: Order,
    /// The one that made it.
    pub sale: Sale,
    /// Those that added to it later, the first one made first (024).
    pub added: Vec<AddedSale>,
    /// All that was bought and not voided since, in the order of the sales.
    pub bought: Vec<SoldItem>,
    /// Each wash and dry of it with the item's name, washes first.
    pub items: Vec<(Run, String)>,
    pub entries: Vec<QueueEntry>,
    /// What each of the entries takes.
    pub things: HashMap<Uuid, Vec<EntryThing>>,
    pub now: OrderNow,
    pub void: SaleState,
    /// When the owner approved the void of its sale.
    pub voided_ms: Option<i64>,
    /// Its first sale needs no more money.
    pub paid: bool,
    /// What the customer still has to pay for all its sales; None once each is paid or voided.
    pub owed_minor: Option<i64>,
    /// What its first sale sold, with the queues of the shop.
    pub sold: Sold,
    additions: Vec<Addition>,
}

impl OrderState {
    /// The name of the item `run` was sold as.
    pub fn item(&self, run: Run) -> Option<&str> {
        let (_, name) = self.items.iter().find(|(r, _)| *r == run)?;
        Some(name)
    }

    /// What `added` would make of it, after the entries it has.
    pub fn with(&self, added: &[Marked]) -> OrderNow {
        let mut steps = self.steps(|_| true);
        steps.extend(added.iter().filter_map(Marked::to_replay));
        order_replay::replay(&self.sold, &self.additions, &steps)
    }

    /// What the steps made by `ms` had made of it, with `added`.
    pub fn as_of(&self, ms: i64, added: &[Marked]) -> OrderNow {
        let mut steps = self.steps(|e| e.ts_ms <= ms);
        steps.extend(added.iter().filter_map(Marked::to_replay));
        let mut additions = self.additions.clone();
        additions.retain(|a| a.ms <= ms);
        order_replay::replay(&self.sold, &additions, &steps)
    }

    /// As the replay reads those of its entries that `count`.
    fn steps(&self, count: impl Fn(&QueueEntry) -> bool) -> Vec<Entry> {
        let entries = self.entries.iter().filter(|e| count(e));
        steps(entries, &self.things)
    }

    /// Those that added to it later and that it still has.
    pub fn counted(&self) -> impl Iterator<Item = &AddedSale> {
        self.added.iter().filter(|a| a.counts(self.voided_ms))
    }

    /// The step that the last of it was released by; None while something is in the shop.
    pub fn release(&self) -> Option<&QueueEntry> {
        self.entry(self.now.release()?.entry)
    }

    pub fn entry(&self, id: Uuid) -> Option<&QueueEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// What the mark `entry` names; nothing for one from before 028.
    pub fn things_of(&self, entry: Uuid) -> Vec<Thing> {
        let things = self.things.get(&entry).into_iter().flatten();
        things.filter_map(thing_of).collect()
    }

    /// What the first sale had there, without what was taken with it.
    pub fn item_at(&self, line: i64, part: Option<i64>) -> Option<&SoldItem> {
        let mut items = self.bought.iter().filter(|i| i.taken_with.is_none());
        items.find(|i| i.sale_id == self.sale.id && (i.line_no, i.part_no) == (line, part))
    }

    /// Whether number `piece` of line `line_no` is out, or all of the order: nothing is added to it.
    pub fn is_out(&self, line_no: i64, piece: i64) -> bool {
        let out = |thing| self.now.things().contains(&thing) && !self.now.is_here(thing);
        self.now.stage == Stage::Released
            || things::added_to(&self.bought, self.sale.id, line_no, piece).is_some_and(out)
    }

    fn stands(&self, entry: &QueueEntry) -> bool {
        self.now.outcome(entry.id) == Some(Outcome::Stands)
    }

    /// When `run` came out of its machine; None while it is in it.
    pub fn out_ms(&self, run: Run) -> Option<i64> {
        let steps = self.steps(|e| e.step != QueueStep::Undo && self.stands(e));
        let is_in = |upto: usize| {
            let now = order_replay::replay(&self.sold, &self.additions, &steps[..upto]);
            now.run(run).is_some_and(|r| r.state == RunState::In)
        };
        let put_in = (1..=steps.len()).find(|upto| is_in(*upto))?;
        let out = (put_in + 1..=steps.len()).find(|upto| !is_in(*upto))?;
        Some(steps[out - 1].ts_ms)
    }

    /// When it left the queue; None while it is in it. A voided one stays while clothes of it are
    /// in the shop (research R15), unless some of it was given back before that (028).
    pub fn left_ms(&self) -> Option<i64> {
        match self.voided_ms {
            _ if self.now.stage == Stage::Released => Some(self.now.since_ms),
            Some(ms) if !self.now.handled => Some(ms),
            Some(ms) if self.now.releases.iter().any(|r| r.ms < ms) => Some(ms),
            _ => None,
        }
    }
}

/// The orders in the queue of `shop`, those sold first at the front.
pub async fn in_queue(shop: Uuid) -> laravel::Result<Vec<OrderState>> {
    // Narrows what is replayed below, so that old orders are not read again for ever. A release of
    // the last thing counts unless one is taken back, or something was added before it that came
    // later; a voided order never handled has left.
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o JOIN sales s ON s.id = o.sale_id
         WHERE o.shop_id = {shop} AND (
             NOT EXISTS (SELECT 1 FROM queue_entries r
                         WHERE r.order_id = o.id AND r.step = 'released' AND r.leaves_some = 0)
             OR EXISTS (SELECT 1 FROM queue_entries r
                        JOIN queue_entries x
                          ON x.order_id = r.order_id AND x.submit_key = r.submit_key
                        JOIN queue_entries u ON u.undoes_id = x.id
                        WHERE r.order_id = o.id AND r.step = 'released')
             OR EXISTS (SELECT 1 FROM queue_entries r
                        JOIN order_additions a ON a.order_id = r.order_id
                        JOIN sales t ON t.id = a.sale_id
                        WHERE r.order_id = o.id AND r.step = 'released'
                          AND t.ts_ms < r.ts_ms AND t.arrived_ms > r.arrived_ms)
         ) AND (
             EXISTS (SELECT 1 FROM queue_entries e
                     WHERE e.order_id = o.id
                       AND e.step IN ('put_in', 'packed', 'started', 'finished'))
             OR NOT EXISTS (SELECT 1 FROM void_requests v
                            JOIN void_decisions d ON d.request_id = v.id
                            WHERE v.sale_id = o.sale_id AND d.outcome = 'approve'))
         ORDER BY s.ts_ms, o.id"
    )
    .select_as()
    .await?;
    let mut states = of(orders).await?;
    states.retain(|o| o.left_ms().is_none());
    Ok(states)
}

/// The orders of `shop` but `known` that said since `from_ms` something of a machine that ran, or
/// whose clothes others can have joined in one: up to `quiet_ms` after they went in, or were said to
/// be still in it.
pub async fn that_said(
    shop: Uuid,
    from_ms: i64,
    quiet_ms: i64,
    known: &[OrderState],
) -> laravel::Result<Vec<OrderState>> {
    let mut orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o
         WHERE o.id IN (SELECT e.order_id FROM queue_entries e
                        WHERE e.shop_id = {shop}
                          AND e.step IN ('put_in', 'move', 'still_in')
                          AND e.ts_ms >= {from_ms}
                          AND (e.running IS NOT NULL OR EXISTS (
                              SELECT 1 FROM queue_entries t
                              WHERE t.shop_id = e.shop_id AND t.step IN ('put_in', 'move')
                                AND (e.machine_id IS NULL OR t.machine_id = e.machine_id)
                                AND t.ts_ms BETWEEN e.ts_ms AND e.ts_ms + {quiet_ms}
                                AND t.running = 'in_it')))"
    )
    .select_as()
    .await?;
    orders.retain(|order| !known.iter().any(|k| k.order.id == order.id));
    of(orders).await
}

/// The orders of `shop` released in `[from_ms, to_ms)`, the last one first.
pub async fn released(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<OrderState>> {
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o
         WHERE o.shop_id = {shop} AND EXISTS (
             SELECT 1 FROM queue_entries e
             WHERE e.order_id = o.id AND e.step = 'released'
               AND e.ts_ms >= {from_ms} AND e.ts_ms < {to_ms})"
    )
    .select_as()
    .await?;
    let mut states = of(orders).await?;
    states.retain(|o| {
        o.release()
            .is_some_and(|e| (from_ms..to_ms).contains(&e.ts_ms))
    });
    states.sort_by_key(|o| std::cmp::Reverse((o.now.since_ms, o.order.id)));
    Ok(states)
}

/// The orders of `shop` with clothes put in in `[from_ms, to_ms)`, and at any time in `machine`.
pub async fn put_in(
    shop: Uuid,
    machine: Uuid,
    from_ms: i64,
    to_ms: i64,
) -> laravel::Result<Vec<OrderState>> {
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o
         WHERE o.shop_id = {shop}
           AND EXISTS (SELECT 1 FROM queue_entries e
                       WHERE e.order_id = o.id AND e.machine_id = {machine})
           AND EXISTS (SELECT 1 FROM queue_entries e
                       WHERE e.order_id = o.id AND e.step = 'put_in'
                         AND e.ts_ms >= {from_ms} AND e.ts_ms < {to_ms})"
    )
    .select_as()
    .await?;
    of(orders).await
}

impl Marked {
    fn to_replay(&self) -> Option<Entry> {
        self.entry.to_replay(&self.things)
    }
}

fn steps<'a>(
    entries: impl IntoIterator<Item = &'a QueueEntry>,
    things: &HashMap<Uuid, Vec<EntryThing>>,
) -> Vec<Entry> {
    let of = |entry: &QueueEntry| things.get(&entry.id).map_or(&[][..], Vec::as_slice);
    let entries = entries.into_iter();
    entries.filter_map(|e| e.to_replay(of(e))).collect()
}

/// The runs of `kind` in `bought`, numbered from 1, each with its item's name.
fn runs(bought: &[SoldItem], kind: MachineKind) -> Vec<(Run, String)> {
    (1..)
        .map(|no| Run { kind, no })
        .zip(SoldItem::runs(bought, kind))
        .collect()
}
