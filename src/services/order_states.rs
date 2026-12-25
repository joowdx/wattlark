//! What each order sold and what its steps have made of it, from the database.

use std::collections::HashMap;

use laravel::db;
use laravel::str::Uuid;

use crate::models::{
    LaterPayment, MachineKind, Order, Payment, QueueEntry, QueueStep, Sale, SaleLine, SaleState,
    VoidHistory,
};
use crate::services::order_replay::{self, Entry, OrderNow, Outcome, Run, RunState, Sold, Stage};

pub struct OrderState {
    pub order: Order,
    pub sale: Sale,
    /// Each wash and dry sold with the item's name, washes first, in the order of the sale's lines.
    pub items: Vec<(Run, String)>,
    pub entries: Vec<QueueEntry>,
    pub now: OrderNow,
    pub void: SaleState,
    /// When the owner approved the void of its sale.
    pub voided_ms: Option<i64>,
    /// What the customer still has to pay; None once it is paid or its sale is voided.
    pub owed_minor: Option<i64>,
}

impl OrderState {
    /// The name of the item `run` was sold as.
    pub fn item(&self, run: Run) -> Option<&str> {
        let (_, name) = self.items.iter().find(|(r, _)| *r == run)?;
        Some(name)
    }

    /// What `added` would make of it, after the entries it has.
    pub fn with(&self, added: &[QueueEntry]) -> OrderNow {
        let sold = sold(&self.items, self.sale.ts_ms);
        order_replay::replay(sold, &steps(self.entries.iter().chain(added)))
    }

    /// What the steps made by `ms` had made of it, with `added`.
    pub fn as_of(&self, ms: i64, added: &[QueueEntry]) -> OrderNow {
        let by_then = self.entries.iter().filter(|e| e.ts_ms <= ms);
        let sold = sold(&self.items, self.sale.ts_ms);
        order_replay::replay(sold, &steps(by_then.chain(added)))
    }

    /// The step it was released by; None while it is not.
    pub fn release(&self) -> Option<&QueueEntry> {
        let last = self.now.undoes_next?;
        let entry = self.entries.iter().find(|e| e.id == last)?;
        (self.now.stage == Stage::Released).then_some(entry)
    }

    /// It was released before it was ready.
    pub fn released_early(&self) -> bool {
        let packed = |e: &QueueEntry| e.step == QueueStep::Packed && self.stands(e);
        self.now.stage == Stage::Released && !self.entries.iter().any(packed)
    }

    fn stands(&self, entry: &QueueEntry) -> bool {
        self.now.outcome(entry.id) == Some(Outcome::Stands)
    }

    /// When `run` came out of its machine; None while it is in it.
    pub fn out_ms(&self, run: Run) -> Option<i64> {
        let counted = |e: &&QueueEntry| e.step != QueueStep::Undo && self.stands(e);
        let steps: Vec<&QueueEntry> = self.entries.iter().filter(counted).collect();
        let is_in = |upto: usize| {
            let sold = sold(&self.items, self.sale.ts_ms);
            let now = order_replay::replay(sold, &self::steps(steps[..upto].iter().copied()));
            now.run(run).is_some_and(|r| r.state == RunState::In)
        };
        let put_in = (1..=steps.len()).find(|upto| is_in(*upto))?;
        let out = (put_in + 1..=steps.len()).find(|upto| !is_in(*upto))?;
        Some(steps[out - 1].ts_ms)
    }

    /// When it left the queue; None while it is in it. A voided one stays while clothes of it are
    /// in the shop (research R15).
    pub fn left_ms(&self) -> Option<i64> {
        match self.voided_ms {
            _ if self.now.stage == Stage::Released => Some(self.now.since_ms),
            Some(ms) if !self.now.handled => Some(ms),
            _ => None,
        }
    }
}

/// The orders in the queue of `shop`, those sold first at the front.
pub async fn in_queue(shop: Uuid) -> laravel::Result<Vec<OrderState>> {
    // Narrows what is replayed below, so that old orders are not read again for ever. A release
    // counts unless its submission is taken back; a voided order never handled has left.
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o JOIN sales s ON s.id = o.sale_id
         WHERE o.shop_id = {shop} AND (
             NOT EXISTS (SELECT 1 FROM queue_entries r
                         WHERE r.order_id = o.id AND r.step = 'released')
             OR EXISTS (SELECT 1 FROM queue_entries r
                        JOIN queue_entries x
                          ON x.order_id = r.order_id AND x.submit_key = r.submit_key
                        JOIN queue_entries u ON u.undoes_id = x.id
                        WHERE r.order_id = o.id AND r.step = 'released')
         ) AND (
             EXISTS (SELECT 1 FROM queue_entries e
                     WHERE e.order_id = o.id AND e.step IN ('put_in', 'packed'))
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

/// The state of each of `orders`, in their order, with a fixed number of queries.
pub async fn of(orders: Vec<Order>) -> laravel::Result<Vec<OrderState>> {
    let sale_ids: Vec<Uuid> = orders.iter().map(|o| o.sale_id).collect();
    let voids = VoidHistory::of(&sale_ids).await?;
    let paid = LaterPayment::counted(sale_ids.iter().copied()).await?;
    let mut sales: HashMap<Uuid, Sale> = Sale::query()
        .filter(Sale::id.is_in(sale_ids.iter().copied()))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.id, s))
        .collect();
    let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
    for line in SaleLine::query()
        .filter(SaleLine::sale_id.is_in(sale_ids))
        .order_by(SaleLine::line_no.asc())
        .get()
        .await?
    {
        lines.entry(line.sale_id).or_default().push(line);
    }
    let mut entries: HashMap<Uuid, Vec<QueueEntry>> = HashMap::new();
    for entry in QueueEntry::query()
        .filter(QueueEntry::order_id.is_in(orders.iter().map(|o| o.id)))
        .order_by(QueueEntry::ts_ms.asc())
        .order_by(QueueEntry::arrived_ms.asc())
        .order_by(QueueEntry::submit_key.asc())
        .order_by(QueueEntry::position.asc())
        .get()
        .await?
    {
        entries.entry(entry.order_id).or_default().push(entry);
    }
    Ok(orders
        .into_iter()
        .filter_map(|order| {
            let sale = sales.remove(&order.sale_id)?;
            let lines = lines.remove(&order.sale_id).unwrap_or_default();
            let entries = entries.remove(&order.id).unwrap_or_default();
            let history = voids.get(&sale.id).cloned().unwrap_or_default();
            let owed = sale.payment == Payment::Later && !paid.contains_key(&sale.id);
            Some(state(order, sale, &lines, entries, &history, owed))
        })
        .collect())
}

fn state(
    order: Order,
    sale: Sale,
    lines: &[SaleLine],
    entries: Vec<QueueEntry>,
    voids: &VoidHistory,
    owed: bool,
) -> OrderState {
    let items = [MachineKind::Washer, MachineKind::Dryer].map(|kind| runs(lines, kind));
    let items = items.concat();
    OrderState {
        now: order_replay::replay(sold(&items, sale.ts_ms), &steps(&entries)),
        owed_minor: (owed && voids.approved_ms().is_none()).then_some(sale.total_minor),
        items,
        order,
        sale,
        entries,
        void: voids.state(),
        voided_ms: voids.approved_ms(),
    }
}

fn steps<'a>(entries: impl IntoIterator<Item = &'a QueueEntry>) -> Vec<Entry> {
    let entries = entries.into_iter();
    entries.filter_map(QueueEntry::to_replay).collect()
}

fn sold(items: &[(Run, String)], ms: i64) -> Sold {
    let count = |kind| items.iter().filter(|(run, _)| run.kind == kind).count() as i64;
    Sold {
        washes: count(MachineKind::Washer),
        dries: count(MachineKind::Dryer),
        ms,
    }
}

/// The runs of `kind` in `lines`, numbered from 1, each with its item's name.
fn runs(lines: &[SaleLine], kind: MachineKind) -> Vec<(Run, String)> {
    lines
        .iter()
        .filter(|l| l.item_kind.machine() == Some(kind))
        .flat_map(|l| (0..l.quantity).map(|_| l.item_name.clone()))
        .zip(1..)
        .map(|(name, no)| (Run { kind, no }, name))
        .collect()
}
