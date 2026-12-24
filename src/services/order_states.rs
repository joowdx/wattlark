//! What each order sold and what its steps have made of it, from the database.

use std::collections::HashMap;

use laravel::db;
use laravel::str::Uuid;

use crate::models::{MachineKind, Order, QueueEntry, Sale, SaleLine, VoidHistory};
use crate::services::order_replay::{self, OrderNow, Run, Sold, Stage};

pub struct OrderState {
    pub order: Order,
    pub sale: Sale,
    /// Each wash and dry sold with the item's name, washes first, in the order of the sale's lines.
    pub items: Vec<(Run, String)>,
    pub entries: Vec<QueueEntry>,
    pub now: OrderNow,
    /// When the owner approved the void of its sale.
    pub voided_ms: Option<i64>,
}

impl OrderState {
    /// The name of the item `run` was sold as.
    pub fn item(&self, run: Run) -> Option<&str> {
        let (_, name) = self.items.iter().find(|(r, _)| *r == run)?;
        Some(name)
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
    // A release always counts unless it is taken back, so an order with neither a release nor an
    // undo is in the queue, and one with a release alone is not.
    let orders: Vec<Order> = db::query!(
        "SELECT o.* FROM orders o JOIN sales s ON s.id = o.sale_id
         WHERE o.shop_id = {shop} AND (
             NOT EXISTS (SELECT 1 FROM queue_entries e
                         WHERE e.order_id = o.id AND e.step = 'released')
             OR EXISTS (SELECT 1 FROM queue_entries e
                        WHERE e.order_id = o.id AND e.step = 'undo'))
         ORDER BY s.ts_ms, o.id"
    )
    .select_as()
    .await?;
    let mut states = of(orders).await?;
    states.retain(|o| o.left_ms().is_none());
    Ok(states)
}

/// The state of each of `orders`, in their order, with a fixed number of queries.
pub async fn of(orders: Vec<Order>) -> laravel::Result<Vec<OrderState>> {
    let sale_ids: Vec<Uuid> = orders.iter().map(|o| o.sale_id).collect();
    let voids = VoidHistory::of(&sale_ids).await?;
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
            let voided_ms = voids.get(&sale.id).and_then(VoidHistory::approved_ms);
            Some(state(order, sale, &lines, entries, voided_ms))
        })
        .collect())
}

fn state(
    order: Order,
    sale: Sale,
    lines: &[SaleLine],
    entries: Vec<QueueEntry>,
    voided_ms: Option<i64>,
) -> OrderState {
    let washes = sold(lines, MachineKind::Washer);
    let dries = sold(lines, MachineKind::Dryer);
    let sold = Sold {
        washes: washes.len() as i64,
        dries: dries.len() as i64,
        ms: sale.ts_ms,
    };
    let steps: Vec<_> = entries.iter().filter_map(QueueEntry::to_replay).collect();
    OrderState {
        now: order_replay::replay(sold, &steps),
        items: [washes, dries].concat(),
        order,
        sale,
        entries,
        voided_ms,
    }
}

/// The runs of `kind` in `lines`, numbered from 1, each with its item's name.
fn sold(lines: &[SaleLine], kind: MachineKind) -> Vec<(Run, String)> {
    lines
        .iter()
        .filter(|l| l.item_kind.machine() == Some(kind))
        .flat_map(|l| (0..l.quantity).map(|_| l.item_name.clone()))
        .zip(1..)
        .map(|(name, no)| (Run { kind, no }, name))
        .collect()
}
