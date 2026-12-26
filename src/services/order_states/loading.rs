//! The states of orders, with a fixed number of queries.

use std::collections::HashMap;

use laravel::str::Uuid;

use super::additions::{self, AddedSale};
use super::{OrderState, order_replay, runs, sold, steps};
use crate::models::{
    LaterPayment, MachineKind, Order, OrderAddition, Payment, QueueEntry, Sale, SoldItem,
    VoidHistory,
};

/// The state of each of `orders`, in their order.
pub async fn of(orders: Vec<Order>) -> laravel::Result<Vec<OrderState>> {
    let added = OrderAddition::of_orders(orders.iter().map(|o| o.id)).await?;
    let first = orders.iter().map(|o| o.sale_id);
    let sale_ids: Vec<Uuid> = first.chain(added.iter().map(|a| a.sale_id)).collect();
    let sales = Sale::query().filter(Sale::id.is_in(sale_ids.iter().copied()));
    let sales = sales.get().await?.into_iter();
    let mut read = Read {
        sales: sales.map(|s| (s.id, s)).collect(),
        voids: VoidHistory::of(&sale_ids).await?,
        paid: LaterPayment::counted(sale_ids.iter().copied()).await?,
        bought: SoldItem::of_sales(sale_ids).await?,
        entries: entries(&orders).await?,
        added: HashMap::new(),
    };
    for addition in added {
        read.add(addition);
    }
    Ok(orders.into_iter().filter_map(|o| read.state(o)).collect())
}

async fn entries(orders: &[Order]) -> laravel::Result<HashMap<Uuid, Vec<QueueEntry>>> {
    let entries = QueueEntry::query()
        .filter(QueueEntry::order_id.is_in(orders.iter().map(|o| o.id)))
        .order_by(QueueEntry::ts_ms.asc())
        .order_by(QueueEntry::arrived_ms.asc())
        .order_by(QueueEntry::submit_key.asc())
        .order_by(QueueEntry::position.asc())
        .get()
        .await?;
    let mut by_order: HashMap<Uuid, Vec<QueueEntry>> = HashMap::new();
    for entry in entries {
        by_order.entry(entry.order_id).or_default().push(entry);
    }
    Ok(by_order)
}

/// What was read for all of the orders, by sale and by order.
struct Read {
    sales: HashMap<Uuid, Sale>,
    voids: HashMap<Uuid, VoidHistory>,
    paid: HashMap<Uuid, LaterPayment>,
    bought: HashMap<Uuid, Vec<SoldItem>>,
    entries: HashMap<Uuid, Vec<QueueEntry>>,
    added: HashMap<Uuid, Vec<AddedSale>>,
}

impl Read {
    fn is_paid(&self, sale: &Sale) -> bool {
        sale.payment != Payment::Later || self.paid.contains_key(&sale.id)
    }

    fn add(&mut self, addition: OrderAddition) {
        let Some(sale) = self.sales.remove(&addition.sale_id) else {
            return;
        };
        let history = self.voids.remove(&sale.id).unwrap_or_default();
        let added = AddedSale {
            paid: self.is_paid(&sale),
            void: history.state(),
            voided_ms: history.approved_ms(),
            reason: addition.reason,
            tracked: false,
            sale,
        };
        self.added.entry(addition.order_id).or_default().push(added);
    }

    fn state(&mut self, order: Order) -> Option<OrderState> {
        let sale = self.sales.remove(&order.sale_id)?;
        let mut bought = self.bought.remove(&sale.id).unwrap_or_default();
        let entries = self.entries.remove(&order.id).unwrap_or_default();
        let history = self.voids.remove(&sale.id).unwrap_or_default();
        let voided_ms = history.approved_ms();
        let mut added = self.added.remove(&order.id).unwrap_or_default();
        added.sort_by_key(|a| (a.sale.ts_ms, a.sale.arrived_ms, a.sale.id));
        for addition in &mut added {
            let sold = self.bought.remove(&addition.sale.id).unwrap_or_default();
            addition.tracked = additions::any_tracked(&sold, &bought);
            if addition.counts(voided_ms) {
                bought.extend(sold);
            }
        }
        let items = [MachineKind::Washer, MachineKind::Dryer].map(|kind| runs(&bought, kind));
        let items = items.concat();
        let paid = self.is_paid(&sale);
        let owed = (!paid && voided_ms.is_none()).then_some(sale.total_minor);
        let owed = owed.into_iter();
        let owed = owed.chain(added.iter().filter_map(AddedSale::owed_minor));
        let counted = additions::counted(voided_ms, &added);
        Some(OrderState {
            now: order_replay::replay(sold(&items, &bought, &sale), &counted, &steps(&entries)),
            owed_minor: owed.reduce(|sum, minor| sum + minor),
            items,
            bought,
            order,
            sale,
            added,
            entries,
            void: history.state(),
            voided_ms,
            paid,
        })
    }
}
