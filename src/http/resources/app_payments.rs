//! The attendant API's money taken for an order after it was sold (014 contracts/attendant-api.md
//! "Changed shapes").

use laravel::str::Uuid;
use serde::Serialize;

use super::{EarlierPayment, MethodRef, OrderRef, PaymentInfo};
use crate::models::{PaymentUndoRequest, PhotoState, Shift, Shop, UndoState, User};
use crate::services::money_taken::{self, Taken};
use crate::services::shift_places;

/// A payment for a sale to be paid later.
#[derive(Debug, Serialize)]
pub struct AppPayment {
    pub id: Uuid,
    /// The app's own key for it.
    pub key: String,
    pub order: OrderRef,
    pub ts_ms: i64,
    pub amount_minor: i64,
    /// None for cash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<MethodRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<PhotoState>,
    /// What became of the last request to take it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undo: Option<AppUndo>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppUndo {
    Requested,
    Undone,
    Rejected,
}

impl From<EarlierPayment> for AppPayment {
    fn from(earlier: EarlierPayment) -> Self {
        Self::new(earlier.order, earlier.payment)
    }
}

impl AppPayment {
    pub(super) fn new(order: OrderRef, taken: PaymentInfo) -> Self {
        let photo = taken.payment.photo;
        Self {
            id: taken.id,
            key: taken.key,
            order,
            ts_ms: taken.ts_ms,
            amount_minor: taken.amount.minor,
            method: taken.payment.method,
            reference: taken.payment.reference,
            photo: (photo != PhotoState::None).then_some(photo),
            undo: match taken.undo {
                UndoState::None => None,
                UndoState::Pending => Some(AppUndo::Requested),
                UndoState::Undone => Some(AppUndo::Undone),
                UndoState::Rejected => Some(AppUndo::Rejected),
            },
        }
    }
}

/// An order sold in a shift that nobody has paid.
#[derive(Debug, Serialize)]
pub struct AppUnpaid {
    pub order: OrderRef,
    pub total_minor: i64,
}

/// What a shift's money has besides its sales.
#[derive(Debug, Serialize)]
pub struct AppOrdersMoney {
    /// Its sales that nobody had paid when it closed, or has paid now while it is open.
    pub not_paid: Vec<AppUnpaid>,
    /// Money it took for sales of other shifts, all of it in its figures.
    pub earlier: Vec<AppPayment>,
}

impl AppOrdersMoney {
    pub async fn load(shop: &Shop, shift: &Shift, viewer: &User) -> laravel::Result<Self> {
        let placed = shift_places::sales_of(std::slice::from_ref(shift)).await?;
        let mut taken = money_taken::in_shifts(std::slice::from_ref(shift), &placed).await?;
        taken.retain(|t| {
            if shift.is_open() {
                t.counts()
            } else {
                at_closing(t)
            }
        });
        let earlier = EarlierPayment::among(&taken, viewer, &shop.currency).await?;
        let not_paid = money_taken::not_paid(shift, &placed).await?;
        let ids: Vec<Uuid> = not_paid.iter().map(|s| s.id).collect();
        let orders = OrderRef::of_sales(&ids).await?;
        let unpaid = not_paid.iter().filter_map(|sale| {
            Some(AppUnpaid {
                order: *orders.get(&sale.id)?,
                total_minor: sale.total_minor,
            })
        });
        Ok(Self {
            not_paid: unpaid.collect(),
            earlier: earlier.into_iter().map(AppPayment::from).collect(),
        })
    }
}

/// In the figures stored when its shift closed.
fn at_closing(taken: &Taken) -> bool {
    !taken.after_closing && taken.paid_at_closing
}

/// A request to take a payment back.
#[derive(Debug, Serialize)]
pub struct AppPaymentUndo {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub reason: String,
    pub ts_ms: i64,
}

impl From<PaymentUndoRequest> for AppPaymentUndo {
    fn from(request: PaymentUndoRequest) -> Self {
        Self {
            id: request.id,
            payment_id: request.payment_id,
            reason: request.reason,
            ts_ms: request.ts_ms,
        }
    }
}
