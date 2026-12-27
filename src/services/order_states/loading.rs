//! The states of orders, with a fixed number of queries.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use laravel::str::Uuid;

use super::{AddedSale, OrderState, order_replay, runs, steps, things};
use crate::models::{
    EntryThing, LaterPayment, MachineKind, Order, OrderAddition, OwnQueue, Payment, QueueEntry,
    Sale, SoldItem, VoidHistory,
};
use crate::services::order_replay::QueueSteps;

/// The state of each of `orders`, in their order.
pub async fn of(orders: Vec<Order>) -> laravel::Result<Vec<OrderState>> {
    let added = OrderAddition::of_orders(orders.iter().map(|o| o.id)).await?;
    let first = orders.iter().map(|o| o.sale_id);
    let sale_ids: Vec<Uuid> = first.chain(added.iter().map(|a| a.sale_id)).collect();
    let sales = Sale::query().filter(Sale::id.is_in(sale_ids.iter().copied()));
    let sales = sales.get().await?.into_iter();
    let entries = entries(&orders).await?;
    let marks = entries.values().flatten().filter(|e| e.takes_things());
    let mut read = Read {
        things: EntryThing::of(marks.map(|e| e.id)).await?,
        queues: queues(&orders).await?,
        sales: sales.map(|s| (s.id, s)).collect(),
        voids: VoidHistory::of(&sale_ids).await?,
        paid: LaterPayment::counted(sale_ids.iter().copied()).await?,
        bought: SoldItem::of_sales(sale_ids).await?,
        entries,
        added: HashMap::new(),
    };
    for addition in added {
        read.add(addition);
    }
    Ok(orders.into_iter().filter_map(|o| read.state(o)).collect())
}

async fn queues(orders: &[Order]) -> laravel::Result<HashMap<Uuid, Vec<QueueSteps>>> {
    let mut of_shop = HashMap::new();
    for order in orders {
        if let Entry::Vacant(shop) = of_shop.entry(order.shop_id) {
            let queues = OwnQueue::all_of(order.shop_id).await?;
            shop.insert(things::steps_of(queues));
        }
    }
    Ok(of_shop)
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
    things: HashMap<Uuid, Vec<EntryThing>>,
    /// By shop.
    queues: HashMap<Uuid, Vec<QueueSteps>>,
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
        for addition in &added {
            let sold = self.bought.remove(&addition.sale.id).unwrap_or_default();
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
        let queues = self.queues.get(&order.shop_id).cloned();
        let sold = things::sold(&bought, &sale, queues.unwrap_or_default());
        let additions = things::additions(voided_ms, &added, &bought);
        let of_entry = |e: &QueueEntry| Some((e.id, self.things.remove(&e.id)?));
        let things = entries.iter().filter_map(of_entry).collect();
        Some(OrderState {
            now: order_replay::replay(&sold, &additions, &steps(&entries, &things)),
            owed_minor: owed.reduce(|sum, minor| sum + minor),
            items,
            bought,
            order,
            sale,
            added,
            entries,
            things,
            sold,
            additions,
            void: history.state(),
            voided_ms,
            paid,
        })
    }
}
