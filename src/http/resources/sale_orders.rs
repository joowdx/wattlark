//! What a sale has to do with an order: the one it made with what was added later, or the one that it
//! added to (024 contracts/attendant-api.md "A sale, wherever it is given").

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::families::NamedValues;
use crate::models::{
    CatalogueItem, ItemKind, NoPhoto, Order, OrderAddition, Sale, SaleAddOn, SaleLine, SaleName,
    SaleState, SoldVariant, VoidHistory,
};
use crate::support::Money;

/// An order by the number that is on the bag.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct OrderRef {
    pub id: Uuid,
    pub number: i64,
}

impl From<&Order> for OrderRef {
    fn from(order: &Order) -> Self {
        let (id, number) = (order.id, order.number);
        Self { id, number }
    }
}

/// An order, with the customer's name until it is erased (018 FR-031).
#[derive(Clone, Debug, Serialize)]
pub struct SaleOrder {
    #[serde(flatten)]
    pub order: OrderRef,
    pub name: Option<String>,
}

/// The order that an extra sale added to, and the first sale of it.
#[derive(Clone, Debug, Serialize)]
pub struct AddsTo {
    #[serde(flatten)]
    pub order: SaleOrder,
    pub sale_id: Uuid,
}

/// A sale that added to an order later.
#[derive(Clone, Debug, Serialize)]
pub struct ExtraSale {
    pub id: Uuid,
    pub ts_ms: i64,
    pub total: MoneyResource,
    pub voided: bool,
}

/// What an extra sale added to a single item of the order's first sale.
#[derive(Clone, Debug, Serialize)]
pub struct ExtraAddOn {
    pub line: i64,
    /// The name of the item that it was taken with.
    pub with: String,
    /// The single item, from 1.
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub unit_price: MoneyResource,
    pub total: MoneyResource,
    pub no_photo: Option<NoPhoto>,
}

/// The orders of some sales, by sale.
#[derive(Default)]
pub(super) struct SaleOrders {
    made: HashMap<Uuid, SaleOrder>,
    adds_to: HashMap<Uuid, AddsTo>,
    extra_sales: HashMap<Uuid, Vec<ExtraSale>>,
    add_ons: HashMap<Uuid, Vec<ExtraAddOn>>,
}

/// What one sale has of [`SaleOrders`].
#[derive(Clone, Debug, Default, Serialize)]
pub struct OfOrder {
    /// The one it made, when it sold a wash, a dry or a tracked service (014, 021).
    pub order: Option<SaleOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adds_to: Option<AddsTo>,
    /// Those that added to its order later, the oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub order_additions: Vec<ExtraSale>,
    /// In place of lines when it added to an order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_ons: Vec<ExtraAddOn>,
}

impl OfOrder {
    /// The order it made or added to.
    pub fn any(&self) -> Option<&SaleOrder> {
        let added_to = self.adds_to.as_ref().map(|to| &to.order);
        self.order.as_ref().or(added_to)
    }
}

impl SaleOrders {
    pub(super) async fn of(sales: &[Uuid], currency: &str) -> laravel::Result<Self> {
        let orders = Order::with_sales(sales.iter().copied()).await?;
        if orders.is_empty() {
            return Ok(Self::default());
        }
        let names = SaleName::of(orders.values().map(|o| o.sale_id)).await?;
        let named = |order: &Order| SaleOrder {
            order: order.into(),
            name: names.get(&order.sale_id).cloned(),
        };
        let (made, added): (Vec<_>, Vec<_>) = orders
            .iter()
            .partition(|(sale, order)| **sale == order.sale_id);
        let adds_to = added.iter().map(|&(&sale, order)| {
            let to = AddsTo {
                order: named(order),
                sale_id: order.sale_id,
            };
            (sale, to)
        });
        Ok(Self {
            adds_to: adds_to.collect(),
            extra_sales: extra_sales(made.iter().map(|&(_, order)| order), currency).await?,
            add_ons: extra_add_ons(added.iter().map(|&(&sale, _)| sale), currency).await?,
            made: made.into_iter().map(|(&id, o)| (id, named(o))).collect(),
        })
    }

    pub(super) fn take(&mut self, sale: Uuid) -> OfOrder {
        OfOrder {
            order: self.made.remove(&sale),
            adds_to: self.adds_to.remove(&sale),
            order_additions: self.extra_sales.remove(&sale).unwrap_or_default(),
            add_ons: self.add_ons.remove(&sale).unwrap_or_default(),
        }
    }
}

/// By the first sale of each of `orders`.
async fn extra_sales(
    orders: impl Iterator<Item = &Order>,
    currency: &str,
) -> laravel::Result<HashMap<Uuid, Vec<ExtraSale>>> {
    let first: HashMap<Uuid, Uuid> = orders.map(|o| (o.id, o.sale_id)).collect();
    let added = OrderAddition::of_orders(first.keys().copied()).await?;
    let ids: Vec<Uuid> = added.iter().map(|a| a.sale_id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let mut sales = Sale::query().filter(Sale::id.is_in(ids)).get().await?;
    sales.sort_by_key(|sale| (sale.ts_ms, sale.arrived_ms, sale.id));
    let mut found: HashMap<Uuid, Vec<ExtraSale>> = HashMap::new();
    for sale in sales {
        let to = added.iter().find(|a| a.sale_id == sale.id);
        let Some(first) = to.and_then(|a| first.get(&a.order_id)) else {
            continue;
        };
        found.entry(*first).or_default().push(ExtraSale {
            id: sale.id,
            ts_ms: sale.ts_ms,
            total: MoneyResource::new(Money(sale.total_minor), currency),
            voided: voids
                .get(&sale.id)
                .is_some_and(|v| v.state() == SaleState::Voided),
        });
    }
    Ok(found)
}

/// By extra sale, in the order of the lines and single items they were added to.
async fn extra_add_ons(
    sales: impl Iterator<Item = Uuid>,
    currency: &str,
) -> laravel::Result<HashMap<Uuid, Vec<ExtraAddOn>>> {
    let add_ons = SaleAddOn::of(sales.collect::<Vec<_>>()).await?;
    let lines = SaleLine::query()
        .filter(SaleLine::id.is_in(add_ons.iter().map(|a| a.sale_line_id)))
        .order_by(SaleLine::line_no)
        .get()
        .await?;
    let pictures = CatalogueItem::pictures(add_ons.iter().map(|a| a.item_id)).await?;
    let money = |minor: i64| MoneyResource::new(Money(minor), currency);
    let mut of_line = SaleAddOn::by_line(add_ons);
    let mut found: HashMap<Uuid, Vec<ExtraAddOn>> = HashMap::new();
    for line in lines {
        for add_on in of_line.remove(&line.id).unwrap_or_default() {
            let (icon, colour) = pictures.get(&add_on.item_id).cloned().unzip();
            found.entry(add_on.sale_id).or_default().push(ExtraAddOn {
                line: line.line_no,
                with: line.item_name.clone(),
                piece: add_on.piece,
                total: money(add_on.total_minor()),
                unit_price: money(add_on.unit_price_minor),
                variant: SoldVariant::read(add_on.variant.as_deref()).map(Into::into),
                item_id: add_on.item_id,
                item_name: add_on.item_name,
                item_kind: add_on.item_kind,
                icon,
                colour,
                quantity: add_on.quantity,
                no_photo: add_on.no_photo,
            });
        }
    }
    Ok(found)
}
