//! What a payment made later has besides any other one (014 US8), and the money for earlier sales.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::sales::{DecisionInfo, VoidInfo};
use super::{OrderRef, PaymentResource};
use crate::models::{
    LaterPayment, Order, Payment, PaymentUndoDecision, PaymentUndoRequest, Payments, Phone, Sale,
    SaleName, Shift, ShiftPolicy, Shop, UndoHistory, UndoState, User,
};
use crate::services::money_taken::Taken;

/// What a payment made later has besides any other one.
pub(super) struct LaterDetail {
    pub key: String,
    /// The shift that took it; none when the owner took it with no shift open.
    pub shift_id: Option<Uuid>,
    pub undo: UndoState,
    /// The requests to take it back, the newest first.
    pub undos: Vec<VoidInfo>,
    pub can_undo: bool,
    /// It is the first one that was not undone.
    pub pays: bool,
}

impl LaterDetail {
    /// By payment; `payments` are by sale.
    pub(super) async fn of(
        payments: &HashMap<Uuid, Payments>,
        viewer: &User,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        if payments.is_empty() {
            return Ok(HashMap::new());
        }
        let known = Known::of(payments).await?;
        let of_sale = |made: &Payments| {
            let counted = made.counted().map(|p| p.id);
            let detail = |(payment, undo): &(LaterPayment, UndoHistory)| {
                let pays = counted == Some(payment.id);
                (payment.id, known.detail(payment, undo, pays, viewer))
            };
            made.0.iter().map(detail).collect::<Vec<_>>()
        };
        Ok(payments.values().flat_map(of_sale).collect())
    }
}

/// Those of `sales`, to be paid later, that `viewer` may ask a void of, as
/// `SalePolicy::request_void` says: the owner any, an attendant while their open shift took the
/// money or nothing did.
pub(super) async fn reachable(
    sales: &[Sale],
    payments: &HashMap<Uuid, Vec<PaymentResource>>,
    viewer: &User,
) -> laravel::Result<HashSet<Uuid>> {
    let later: Vec<&Sale> = sales
        .iter()
        .filter(|s| s.payment == Payment::Later)
        .collect();
    if viewer.is_owner() || later.is_empty() {
        return Ok(later.into_iter().map(|s| s.id).collect());
    }
    let open = Shift::query()
        .filter(Shift::shop_id.is_in(later.iter().map(|s| s.shop_id).collect::<Vec<_>>()))
        .filter(Shift::closed_ms.is_null())
        .get()
        .await?;
    let theirs = |s: &&Shift| ShiftPolicy::reach(viewer, s).allowed();
    let open: Vec<&Shift> = open.iter().filter(theirs).collect();
    let reached = later.into_iter().filter(|sale| {
        let paid = payments
            .get(&sale.id)
            .and_then(|p| p.iter().find(|p| p.pays));
        let mut open = open.iter().filter(|s| s.shop_id == sale.shop_id);
        open.any(|s| paid.is_none_or(|p| p.shift_id == Some(s.id)))
    });
    Ok(reached.map(|s| s.id).collect())
}

/// The names and shifts that the payments of some sales need.
struct Known {
    shifts: HashMap<Uuid, Shift>,
    people: HashMap<Uuid, String>,
    devices: HashMap<Uuid, String>,
}

impl Known {
    async fn of(payments: &HashMap<Uuid, Payments>) -> laravel::Result<Self> {
        let all: Vec<_> = payments.values().flat_map(|p| &p.0).collect();
        let undos = || all.iter().flat_map(|(_, undo)| &undo.0);
        let shifts = Shift::query()
            .filter(Shift::id.is_in(all.iter().filter_map(|(p, _)| p.shift_id)))
            .get()
            .await?;
        let people = undos().map(|(r, _)| r.requested_by);
        let people = people.chain(undos().filter_map(|(_, d)| Some(d.as_ref()?.decided_by)));
        let phones = undos().filter_map(|(r, _)| r.phone_id);
        Ok(Self {
            people: User::names(people.collect::<Vec<_>>()).await?,
            devices: Phone::names(phones.collect::<Vec<_>>()).await?,
            shifts: shifts.into_iter().map(|s| (s.id, s)).collect(),
        })
    }

    fn detail(
        &self,
        payment: &LaterPayment,
        undo: &UndoHistory,
        pays: bool,
        viewer: &User,
    ) -> LaterDetail {
        let shift = payment.shift_id.and_then(|id| self.shifts.get(&id));
        let own = payment.user_id == viewer.id
            && shift.is_some_and(|s| ShiftPolicy::reach(viewer, s).allowed());
        let live = matches!(undo.state(), UndoState::Pending | UndoState::Undone);
        let closed_ms = shift.and_then(|s| s.closed_arrived_ms);
        let undos = undo.0.iter();
        LaterDetail {
            key: payment.submit_key.clone(),
            shift_id: payment.shift_id,
            undo: undo.state(),
            undos: undos
                .map(|(asked, answer)| self.undo(asked, answer.as_ref(), closed_ms))
                .collect(),
            can_undo: !live && (viewer.is_owner() || own),
            pays,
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
    /// The one of its sales that this paid.
    #[serde(skip)]
    pub sale_id: Uuid,
    /// The customer's, until it is erased.
    pub name: Option<String>,
    pub sold_ms: i64,
    pub payment: PaymentResource,
}

impl EarlierPayment {
    /// Those among `taken`, in its order.
    pub async fn among(taken: &[Taken], viewer: &User, shop: &Shop) -> laravel::Result<Vec<Self>> {
        let earlier = taken.iter().filter(|t| t.sale.shift_id != t.shift);
        let earlier: Vec<(&Sale, Uuid)> = earlier
            .filter_map(|t| Some((&t.sale, t.payment.as_ref()?.id)))
            .collect();
        Self::many(earlier, viewer, shop).await
    }

    /// Those of a day with no shift open: everything paid then for a sale of another day or a shift.
    pub async fn with_no_shift(
        taken: &[Taken],
        sales: &[Sale],
        viewer: &User,
        shop: &Shop,
    ) -> laravel::Result<Vec<Self>> {
        let listed = |id: Uuid| sales.iter().any(|s| s.id == id);
        let earlier = taken.iter().filter(|t| !listed(t.sale.id));
        let earlier = earlier.filter_map(|t| Some((&t.sale, t.payment.as_ref()?.id)));
        Self::many(earlier.collect(), viewer, shop).await
    }

    /// `payment`, whatever became of it.
    pub async fn one(
        payment: &LaterPayment,
        viewer: &User,
        shop: &Shop,
    ) -> laravel::Result<Option<Self>> {
        let sale = Sale::find_or_fail(payment.sale_id).await?;
        let found = Self::many(vec![(&sale, payment.id)], viewer, shop).await?;
        Ok(found.into_iter().next())
    }

    async fn many(
        paid: Vec<(&Sale, Uuid)>,
        viewer: &User,
        shop: &Shop,
    ) -> laravel::Result<Vec<Self>> {
        let sales: Vec<Sale> = paid.iter().map(|(sale, _)| (*sale).clone()).collect();
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let made = PaymentResource::of_sales(ids.clone(), viewer, shop).await?;
        let orders = Order::with_sales(ids).await?;
        let names = SaleName::of(orders.values().map(|o| o.sale_id)).await?;
        let row = |(sale, payment): (&Sale, Uuid)| {
            let order = orders.get(&sale.id)?;
            let mut payments = made.get(&sale.id)?.iter();
            Some(Self {
                order: order.into(),
                sale_id: sale.id,
                name: names.get(&order.sale_id).cloned(),
                sold_ms: sale.ts_ms,
                payment: payments
                    .find(|p| p.has_row(payment))?
                    .clone()
                    .for_its_sale(),
            })
        };
        Ok(paid.into_iter().filter_map(row).collect())
    }
}
