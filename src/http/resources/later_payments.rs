//! The payments of a sale to be paid later (014 US8): each one ever made with what became of it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::sale_payments::Details;
use super::sales::{DecisionInfo, OrderRef, PlaceInfo, VoidInfo};
use super::{MoneyResource, SalePaymentResource};
use crate::actions::is_late;
use crate::models::{
    LaterPayment, OrderName, Payment, PaymentUndoDecision, PaymentUndoRequest, Payments, Phone,
    Sale, Shift, ShiftPolicy, UndoHistory, UndoState, User,
};
use crate::services::money_taken::Taken;
use crate::support::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentState {
    /// It pays the sale.
    Counts,
    /// Another one was made first (014 research R11).
    Double,
    Undone,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaymentInfo {
    pub id: Uuid,
    #[serde(skip)]
    pub key: String,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub late: bool,
    pub time_certain: bool,
    pub by: String,
    pub by_owner: bool,
    /// The tablet it came from; none when taken on the web.
    pub device: Option<String>,
    /// The shift that took it; none when the owner took it with no shift open.
    pub place: Option<PlaceInfo>,
    #[serde(flatten)]
    pub payment: SalePaymentResource,
    pub amount: MoneyResource,
    pub state: PaymentState,
    #[serde(skip)]
    pub undo: UndoState,
    /// The requests to take it back, the newest first.
    pub undos: Vec<VoidInfo>,
    pub can_undo: bool,
}

/// What a sale to be paid later has besides any other sale.
pub(super) struct LaterSale {
    /// The first made first.
    pub payments: Vec<PaymentInfo>,
    /// The viewer may ask for a void of the sale, as `SalePolicy::request_void` says.
    pub reachable: bool,
}

impl LaterSale {
    /// By sale, those of `sales` that are to be paid later.
    pub(super) async fn of(
        sales: &[Sale],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let later = sales.iter().filter(|s| s.payment == Payment::Later);
        let later: HashMap<Uuid, Uuid> = later.map(|s| (s.id, s.shop_id)).collect();
        if later.is_empty() {
            return Ok(HashMap::new());
        }
        let payments = Payments::of(later.keys().copied()).await?;
        let known = Known::of(&payments, currency).await?;
        let shops = later.values().copied();
        let open = Shift::query()
            .filter(Shift::shop_id.is_in(shops.collect::<Vec<_>>()))
            .filter(Shift::closed_ms.is_null())
            .get()
            .await?;
        let theirs = |s: &&Shift| ShiftPolicy::reach(viewer, s).allowed();
        let open: Vec<&Shift> = open.iter().filter(theirs).collect();
        let sale = |(sale, shop): (Uuid, Uuid)| {
            let made = payments.get(&sale);
            let counted = made.and_then(Payments::counted);
            let took = |s: &&&Shift| counted.is_none_or(|p| p.shift_id == Some(s.id));
            let reachable = open.iter().filter(|s| s.shop_id == shop).any(|s| took(&s));
            let made = made.into_iter().flat_map(|made| &made.0);
            let payments = made.map(|(payment, undo)| {
                let first = counted.is_some_and(|p| p.id == payment.id);
                known.payment(payment, undo, first, viewer)
            });
            let payments = payments.collect();
            let reachable = viewer.is_owner() || reachable;
            (
                sale,
                Self {
                    payments,
                    reachable,
                },
            )
        };
        Ok(later.into_iter().map(sale).collect())
    }

    /// Nothing pays it.
    pub(super) fn owed(&self) -> bool {
        let pays = |p: &PaymentInfo| p.state == PaymentState::Counts;
        !self.payments.iter().any(pays)
    }
}

/// The names and the methods that the payments of some sales need.
struct Known<'a> {
    details: HashMap<Uuid, SalePaymentResource>,
    shifts: HashMap<Uuid, Shift>,
    people: HashMap<Uuid, String>,
    owners: Vec<Uuid>,
    devices: HashMap<Uuid, String>,
    currency: &'a str,
}

impl<'a> Known<'a> {
    async fn of(payments: &HashMap<Uuid, Payments>, currency: &'a str) -> laravel::Result<Self> {
        let all: Vec<_> = payments.values().flat_map(|p| &p.0).collect();
        let undos = || all.iter().flat_map(|(_, undo)| &undo.0);
        let shifts = Shift::query()
            .filter(Shift::id.is_in(all.iter().filter_map(|(p, _)| p.shift_id)))
            .get()
            .await?;
        let people = all.iter().map(|(p, _)| p.user_id);
        let people = people.chain(shifts.iter().map(|s| s.opened_by));
        let people = people.chain(undos().map(|(r, _)| r.requested_by));
        let people = people.chain(undos().filter_map(|(_, d)| Some(d.as_ref()?.decided_by)));
        let phones = all.iter().filter_map(|(p, _)| p.phone_id);
        let phones = phones.chain(undos().filter_map(|(r, _)| r.phone_id));
        let details = all.iter().map(|(p, _)| Details::from(p));
        Ok(Self {
            details: SalePaymentResource::by_receipt(details.collect(), currency).await?,
            people: User::names(people.collect::<Vec<_>>()).await?,
            devices: Phone::names(phones.collect::<Vec<_>>()).await?,
            owners: User::owner_ids().await?.into_iter().collect(),
            shifts: shifts.into_iter().map(|s| (s.id, s)).collect(),
            currency,
        })
    }

    fn payment(
        &self,
        payment: &LaterPayment,
        undo: &UndoHistory,
        counts: bool,
        viewer: &User,
    ) -> PaymentInfo {
        let shift = payment.shift_id.and_then(|id| self.shifts.get(&id));
        let own = payment.user_id == viewer.id
            && shift.is_some_and(|s| ShiftPolicy::reach(viewer, s).allowed());
        let live = matches!(undo.state(), UndoState::Pending | UndoState::Undone);
        let closed_ms = shift.and_then(|s| s.closed_arrived_ms);
        let details = self.details.get(&payment.id).cloned();
        PaymentInfo {
            id: payment.id,
            key: payment.submit_key.clone(),
            ts_ms: payment.ts_ms,
            arrived_ms: payment.arrived_ms,
            late: is_late(payment.ts_ms, payment.arrived_ms),
            time_certain: payment.time_certain,
            by: self.name(payment.user_id),
            by_owner: self.owners.contains(&payment.user_id),
            device: self.device(payment.phone_id),
            place: shift.map(|s| PlaceInfo {
                shift_id: s.id,
                attendant: self.name(s.opened_by),
            }),
            payment: details.unwrap_or_else(|| SalePaymentResource::plain(payment.payment)),
            amount: MoneyResource::new(Money(payment.amount_minor), self.currency),
            state: match (undo.state(), counts) {
                (UndoState::Undone, _) => PaymentState::Undone,
                (_, true) => PaymentState::Counts,
                (_, false) => PaymentState::Double,
            },
            undo: undo.state(),
            undos: undo
                .0
                .iter()
                .map(|(asked, answer)| self.undo(asked, answer.as_ref(), closed_ms))
                .collect(),
            can_undo: !live && (viewer.is_owner() || own),
        }
    }

    fn undo(
        &self,
        asked: &PaymentUndoRequest,
        answer: Option<&PaymentUndoDecision>,
        closed_ms: Option<i64>,
    ) -> VoidInfo {
        let after = |d: &PaymentUndoDecision| closed_ms.is_some_and(|closed| d.ts_ms > closed);
        VoidInfo {
            id: asked.id,
            reason: asked.reason.clone(),
            requested_by: self.name(asked.requested_by),
            device: self.device(asked.phone_id),
            requested_ms: asked.ts_ms,
            arrived_ms: asked.arrived_ms,
            time_certain: asked.time_certain,
            after_close: answer.is_some_and(after),
            decision: answer.map(|d| DecisionInfo {
                outcome: d.outcome,
                note: d.note.clone(),
                by: self.name(d.decided_by),
                ts_ms: d.ts_ms,
            }),
        }
    }

    fn name(&self, user: Uuid) -> String {
        self.people.get(&user).cloned().unwrap_or_default()
    }

    fn device(&self, phone: Option<Uuid>) -> Option<String> {
        self.devices.get(&phone?).cloned()
    }
}

/// Money a shift, or a day without one, took for a sale that counts elsewhere (014 FR-033).
#[derive(Clone, Debug, Serialize)]
pub struct EarlierPayment {
    pub order: OrderRef,
    /// The customer's, until it is erased.
    pub name: Option<String>,
    pub sold_ms: i64,
    pub payment: PaymentInfo,
}

impl EarlierPayment {
    /// Those among `taken`, in its order.
    pub async fn among(
        taken: &[Taken],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let earlier = taken.iter().filter(|t| t.sale.shift_id != t.shift);
        let earlier: Vec<(&Sale, Uuid)> = earlier
            .filter_map(|t| Some((&t.sale, t.payment.as_ref()?.id)))
            .collect();
        Self::many(earlier, viewer, currency).await
    }

    /// Those of a day with no shift open: everything paid then for a sale of another day or a shift.
    pub async fn with_no_shift(
        taken: &[Taken],
        sales: &[Sale],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let listed = |id: Uuid| sales.iter().any(|s| s.id == id);
        let earlier = taken.iter().filter(|t| !listed(t.sale.id));
        let earlier = earlier.filter_map(|t| Some((&t.sale, t.payment.as_ref()?.id)));
        Self::many(earlier.collect(), viewer, currency).await
    }

    /// `payment`, whatever became of it.
    pub async fn one(
        payment: &LaterPayment,
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Option<Self>> {
        let sale = Sale::find_or_fail(payment.sale_id).await?;
        let found = Self::many(vec![(&sale, payment.id)], viewer, currency).await?;
        Ok(found.into_iter().next())
    }

    async fn many(
        paid: Vec<(&Sale, Uuid)>,
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let sales: Vec<Sale> = paid.iter().map(|(sale, _)| (*sale).clone()).collect();
        let later = LaterSale::of(&sales, viewer, currency).await?;
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let orders = OrderRef::of_sales(&ids).await?;
        let names = OrderName::of(orders.values().map(|o| o.id)).await?;
        let row = |(sale, payment): (&Sale, Uuid)| {
            let order = *orders.get(&sale.id)?;
            let mut payments = later.get(&sale.id)?.payments.iter();
            Some(Self {
                order,
                name: names.get(&order.id).cloned(),
                sold_ms: sale.ts_ms,
                payment: payments.find(|p| p.id == payment)?.clone(),
            })
        };
        Ok(paid.into_iter().filter_map(row).collect())
    }
}
