//! The attendant API's sale and closing shapes (010 attendant-api.md "Shapes").

use laravel::str::Uuid;
use serde::Serialize;

use super::families::NamedValues;
use super::sale_orders::{AddsTo, ExtraAddOn, ExtraSale, OfOrder};
use super::{
    AppMethodTotal, AppOrdersMoney, AppPayment, AppSaleLine, AppShift, MethodRef, OrderRef,
    PaymentResource, SaleResource, ShiftSummary,
};
use crate::models::{ItemKind, Payment, PhotoState, RefSource, SaleState};

#[derive(Debug, Serialize)]
pub struct AppSale {
    pub id: Uuid,
    /// The one that it made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<OrderRef>,
    /// The one that it added to (024).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adds_to: Option<AppAddsTo>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub order_additions: Vec<AppExtraSale>,
    /// What it added to an order; its `lines` are empty then.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_ons: Vec<AppExtraAddOn>,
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

/// The order that a sale added to, and the first sale of it.
#[derive(Debug, Serialize)]
pub struct AppAddsTo {
    #[serde(flatten)]
    pub order: OrderRef,
    pub sale_id: Uuid,
}

/// A sale that added to the order of another one later.
#[derive(Debug, Serialize)]
pub struct AppExtraSale {
    pub id: Uuid,
    pub ts_ms: i64,
    pub total_minor: i64,
    /// Left out unless it is.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub voided: bool,
}

#[derive(Debug, Serialize)]
pub struct AppExtraAddOn {
    pub line: i64,
    pub with: String,
    pub piece: i64,
    pub item_id: Uuid,
    pub item_name: String,
    pub variant: Option<NamedValues>,
    pub item_kind: ItemKind,
    pub quantity: i64,
    pub unit_price_minor: i64,
}

impl From<AddsTo> for AppAddsTo {
    fn from(to: AddsTo) -> Self {
        Self {
            order: to.order.order,
            sale_id: to.sale_id,
        }
    }
}

impl From<ExtraSale> for AppExtraSale {
    fn from(extra: ExtraSale) -> Self {
        Self {
            id: extra.id,
            ts_ms: extra.ts_ms,
            total_minor: extra.total.minor,
            voided: extra.voided,
        }
    }
}

impl From<ExtraAddOn> for AppExtraAddOn {
    fn from(add_on: ExtraAddOn) -> Self {
        Self {
            line: add_on.line,
            with: add_on.with,
            piece: add_on.piece,
            item_id: add_on.item_id,
            item_name: add_on.item_name,
            variant: add_on.variant,
            item_kind: add_on.item_kind,
            quantity: add_on.quantity,
            unit_price_minor: add_on.unit_price.minor,
        }
    }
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
        let own = |p: &PaymentResource| p.pays && p.shift_id == shift;
        let (later, at_once): (Vec<_>, Vec<_>) = sale.payments.into_iter().partition(|p| p.later);
        let taken = later.into_iter().find(own);
        let at_once = at_once.into_iter().next();
        let photo = at_once.as_ref().map(|p| p.photo).unwrap_or_default();
        let ref_source = at_once.as_ref().and_then(|p| p.ref_source);
        let (method, reference) = at_once.map_or((None, None), |p| (p.method, p.reference));
        let any = sale.of_order.any().map(|o| o.order);
        let OfOrder {
            order,
            adds_to,
            order_additions,
            add_ons,
        } = sale.of_order;
        Self {
            id: sale.id,
            order: order.map(|o| o.order),
            adds_to: adds_to.map(Into::into),
            order_additions: order_additions.into_iter().map(Into::into).collect(),
            add_ons: add_ons.into_iter().map(Into::into).collect(),
            name: sale.name,
            key: sale.key,
            ts_ms: sale.ts_ms,
            arrived_ms: sale.arrived_ms,
            late: sale.late,
            time_certain: sale.time_certain,
            recorded_by: sale.recorded_by,
            by_owner: sale.by_owner,
            payment: sale.payment,
            paid: match sale.payment {
                Payment::Later if sale.owed => Paid::Owed,
                Payment::Later => Paid::Later,
                Payment::Cash | Payment::Method => Paid::AtOnce,
            },
            taken: any
                .zip(taken)
                .map(|(order, taken)| AppPayment::new(order, taken.for_its_sale())),
            method,
            reference,
            ref_source,
            photo,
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
