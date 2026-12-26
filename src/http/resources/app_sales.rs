//! The attendant API's catalogue, sale and closing shapes (010 attendant-api.md "Shapes").

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::{
    AppMethodTotal, AppOrdersMoney, AppPayment, AppSaleLine, AppShift, AppShopIcon, MethodRef,
    OfferResource, OrderRef, PartResource, PaymentInfo, PaymentState, SaleResource, ShiftSummary,
};
use crate::actions::machine_statuses::{StatusCode, StoredCycles};
use crate::actions::meter_states::{self, MeterState};
use crate::models::{
    Asks, CatalogueItem, ItemKind, ItemPrice, Machine, MachineKind, Payment, PhotoState, RefSource,
    SaleState, Shop, StockEntry,
};
use crate::services::ChannelLive;
use crate::services::offers::Offers;

/// `GET /catalogue`: active items at their current price, products with their stock (AS1-4).
#[derive(Debug, Serialize)]
pub struct AppCatalogue {
    pub items: Vec<AppItem>,
    pub machines: Vec<AppMachine>,
    pub shop_icon: Option<AppShopIcon>,
}

#[derive(Debug, Serialize)]
pub struct AppItem {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub price_minor: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_hand: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<bool>,
    /// The level at which the app itself marks it low while offline (010 AS2-4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_stock: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub below_zero: Option<bool>,
    /// The picture that the owner chose; a machine's service has none (016 US5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<i64>,
    /// What its sale asks for, and whether the queue follows it (021).
    pub asks_photo: Asks,
    pub asks_name: Asks,
    pub tracked: bool,
    #[serde(flatten)]
    pub offer: OfferResource,
    /// What is in a package now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<PartResource>>,
}

#[derive(Debug, Serialize)]
pub struct AppMachine {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
}

impl AppCatalogue {
    pub async fn load(shop: &Shop) -> laravel::Result<Self> {
        let on_hand = StockEntry::on_hand_all(shop.id).await?;
        let items = CatalogueItem::on_sale(shop.id).await?;
        let offers = Offers::of(shop.id).await?;
        let mut parts = PartResource::of_packages(items.iter().map(|(i, _)| i)).await?;
        let items = items
            .into_iter()
            .map(|(item, price)| {
                let parts = parts.remove(&item.id);
                let units = item
                    .kind
                    .stocked()
                    .then(|| on_hand.get(&item.id).copied().unwrap_or(0));
                let offer = OfferResource::new(&item, &offers);
                AppItem::new(item, &price, units, offer, parts)
            })
            .collect();
        let machines = Machine::listed(shop.id)
            .await?
            .into_iter()
            .filter(|m| m.active)
            .map(|m| AppMachine {
                id: m.id,
                name: m.name,
                kind: m.kind,
            })
            .collect();
        Ok(Self {
            items,
            machines,
            shop_icon: AppShopIcon::of(shop.id).await?,
        })
    }
}

impl AppItem {
    fn new(
        item: CatalogueItem,
        price: &ItemPrice,
        on_hand: Option<i64>,
        offer: OfferResource,
        parts: Option<Vec<PartResource>>,
    ) -> Self {
        Self {
            low: on_hand.map(|units| item.is_low(units)),
            low_stock: item.low_stock,
            below_zero: on_hand.map(|units| units < 0),
            id: item.id,
            kind: item.kind,
            price_minor: price.price_minor,
            unit: item.unit,
            name: item.name,
            on_hand,
            icon: item.icon,
            colour: item.colour,
            asks_photo: item.asks_photo,
            asks_name: item.asks_name,
            tracked: item.tracked,
            offer,
            parts,
        }
    }
}

/// `GET /machine-states`: whether each active machine counts as running. The meters check the
/// attendants' own sales, so no other status and no cause is sent (AS8-11).
#[derive(Debug, Serialize)]
pub struct AppMachineStates {
    pub machines: Vec<AppMachineState>,
}

#[derive(Debug, Serialize)]
pub struct AppMachineState {
    pub id: Uuid,
    pub running: bool,
}

impl AppMachineStates {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let cycles = StoredCycles::of(shop.id).await?;
        let (fitted, _) = meter_states::fitted(shop, live, now_ms).await?;
        let running = |machine: &Machine, meter: &MeterState| {
            cycles.status(machine, None, meter, now_ms).code == StatusCode::Running
        };
        let machines = fitted
            .into_iter()
            .map(|(machine, on)| AppMachineState {
                id: machine.id,
                running: on.is_some_and(|on| running(&machine, &on.state)),
            })
            .collect();
        Ok(Self { machines })
    }
}

#[derive(Debug, Serialize)]
pub struct AppSale {
    pub id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<OrderRef>,
    /// The customer's name of a sale without an order (021).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The app's own key for it.
    pub key: String,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub late: bool,
    pub time_certain: bool,
    pub recorded_by: String,
    pub by_owner: bool,
    pub payment: Payment,
    pub paid: Paid,
    /// The payment that counts of an order paid later, when the sale's own shift took it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub taken: Option<AppPayment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<MethodRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ref_source: Option<RefSource>,
    pub photo: PhotoState,
    pub total_minor: i64,
    pub state: SaleState,
    pub lines: Vec<AppSaleLine>,
}

/// When the customer paid, or that they still owe it (014 FR-031).
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Paid {
    AtOnce,
    Later,
    #[serde(rename = "not_paid")]
    Owed,
}

impl From<SaleResource> for AppSale {
    fn from(sale: SaleResource) -> Self {
        let shift = sale.place.map(|p| p.shift_id);
        let own = |p: &PaymentInfo| p.state == PaymentState::Counts && p.shift_id == shift;
        let taken = sale.payments.into_iter().find(own);
        let order = sale.order.map(|o| o.order);
        Self {
            id: sale.id,
            order,
            name: sale.name,
            key: sale.key,
            ts_ms: sale.ts_ms,
            arrived_ms: sale.arrived_ms,
            late: sale.late,
            time_certain: sale.time_certain,
            recorded_by: sale.recorded_by,
            by_owner: sale.by_owner,
            payment: sale.payment.payment,
            paid: match sale.payment.payment {
                Payment::Later if sale.owed => Paid::Owed,
                Payment::Later => Paid::Later,
                Payment::Cash | Payment::Method => Paid::AtOnce,
            },
            taken: order
                .zip(taken)
                .map(|(order, taken)| AppPayment::new(order, taken)),
            method: sale.payment.method,
            reference: sale.payment.reference,
            ref_source: sale.payment.ref_source,
            photo: sale.payment.photo,
            total_minor: sale.total.minor,
            state: sale.state,
            lines: sale.lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// `GET /shifts/current`: the attendant's open shift with its sales, newest first.
#[derive(Debug, Serialize)]
pub struct AppShiftSales {
    #[serde(flatten)]
    pub shift: AppShift,
    pub sales: Vec<AppSale>,
    #[serde(flatten)]
    pub orders: AppOrdersMoney,
}

/// A `shift_close` record: the closed shift and what the drawer should hold (AS1-7).
#[derive(Debug, Serialize)]
pub struct AppClosing {
    pub shift: AppShift,
    pub summary: AppClosingSummary,
}

#[derive(Debug, Serialize)]
pub struct AppClosingSummary {
    pub expected_minor: i64,
    pub difference_minor: i64,
    pub methods: Vec<AppMethodTotal>,
    pub pending_voids: Vec<Uuid>,
    #[serde(flatten)]
    pub orders: AppOrdersMoney,
}

impl AppClosing {
    pub fn new(
        shift: AppShift,
        summary: &ShiftSummary,
        sales: &[AppSale],
        orders: AppOrdersMoney,
    ) -> Self {
        let pending_voids = sales
            .iter()
            .filter(|s| s.state == SaleState::VoidPending)
            .map(|s| s.id)
            .collect();
        let methods = shift.methods.clone().unwrap_or_default();
        Self {
            shift,
            summary: AppClosingSummary {
                expected_minor: summary.expected.minor,
                difference_minor: summary.difference.as_ref().map_or(0, |d| d.minor),
                methods,
                pending_voids,
                orders,
            },
        }
    }
}
