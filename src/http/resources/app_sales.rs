//! The attendant API's sale and closing shapes (010 attendant-api.md "Shapes").

use laravel::str::Uuid;
use serde::Serialize;

use super::{
    AppMethodTotal, AppOrdersMoney, AppPayment, AppSaleLine, AppShift, MethodRef, OrderRef,
    PaymentInfo, PaymentState, SaleResource, ShiftSummary,
};
use crate::models::{Payment, PhotoState, RefSource, SaleState};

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
