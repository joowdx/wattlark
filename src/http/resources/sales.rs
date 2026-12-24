use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::later_payments::{LaterSale, PaymentInfo};
use super::{MoneyResource, SalePaymentResource};
use crate::actions::is_late;
use crate::models::{
    CatalogueItem, ItemKind, Order, Outcome, Phone, Sale, SaleLine, SaleState, Shift, ShiftPolicy,
    User, VoidHistory,
};
use crate::support::Money;

#[derive(Clone, Debug, Serialize)]
pub struct SaleLineResource {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub unit_price: MoneyResource,
    pub line_total: MoneyResource,
}

#[derive(Clone, Debug, Serialize)]
pub struct DecisionInfo {
    pub outcome: Outcome,
    pub note: Option<String>,
    pub by: String,
    pub ts_ms: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct VoidInfo {
    pub id: Uuid,
    pub reason: String,
    pub requested_by: String,
    /// The phone it came from; none when made on the web.
    pub device: Option<String>,
    pub requested_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub decision: Option<DecisionInfo>,
    pub after_close: bool,
}

/// The shift a sale is in, and whose it is.
#[derive(Clone, Debug, Serialize)]
pub struct PlaceInfo {
    pub shift_id: Uuid,
    pub attendant: String,
}

/// A sale as the counter and the owner's screens show it (003 contracts/ui-props.md `Sale`).
#[derive(Clone, Debug, Serialize)]
pub struct SaleResource {
    pub id: Uuid,
    /// Its order, when it sold a wash or a dry (014).
    pub order: Option<OrderRef>,
    #[serde(skip)]
    pub key: String,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    /// It reached the server more than a minute after it was made (013 research R11).
    pub late: bool,
    pub time_certain: bool,
    pub recorded_by: String,
    pub by_owner: bool,
    /// None for an owner's sale with no shift.
    pub place: Option<PlaceInfo>,
    /// The phone it came from; none when made on the web.
    pub device: Option<String>,
    #[serde(flatten)]
    pub payment: SalePaymentResource,
    /// It was to be paid later and nobody has paid it (014).
    pub owed: bool,
    /// Every payment made for it later, the first made first.
    pub payments: Vec<PaymentInfo>,
    pub total: MoneyResource,
    pub lines: Vec<SaleLineResource>,
    pub state: SaleState,
    pub voids: Vec<VoidInfo>,
    pub can_request_void: bool,
}

/// An order by the number that is on the bag.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct OrderRef {
    pub id: Uuid,
    pub number: i64,
}

impl OrderRef {
    /// By sale; a sale of only products and services has none.
    pub(super) async fn of_sales(sales: &[Uuid]) -> laravel::Result<HashMap<Uuid, Self>> {
        let orders = Order::query()
            .filter(Order::sale_id.is_in(sales.iter().copied()))
            .get()
            .await?;
        let reference = |o: Order| {
            let (id, number) = (o.id, o.number);
            (o.sale_id, Self { id, number })
        };
        Ok(orders.into_iter().map(reference).collect())
    }
}

impl SaleResource {
    /// `sales` with their lines, voids, names and shifts, of which `shifts` are read already.
    /// `viewer` decides `can_request_void`: a sale with no pending or approved void, within the
    /// viewer's reach (003 research R12) and, for an attendant, their own (011 AS1-7).
    pub async fn many(
        sales: Vec<Sale>,
        shifts: &[Shift],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let shifts = with_missing(shifts, &sales).await?;
        let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
        for line in SaleLine::query()
            .filter(SaleLine::sale_id.is_in(ids.iter().copied()))
            .order_by(SaleLine::line_no)
            .get()
            .await?
        {
            lines.entry(line.sale_id).or_default().push(line);
        }
        let mut payments = SalePaymentResource::many(&sales, currency).await?;
        let mut later = LaterSale::of(&sales, viewer, currency).await?;
        let mut orders = OrderRef::of_sales(&ids).await?;
        let pictures = CatalogueItem::pictures(lines.values().flatten().map(|l| l.item_id)).await?;
        let mut voids = VoidHistory::of(&ids).await?;
        let people = sales
            .iter()
            .map(|s| s.recorded_by)
            .chain(shifts.iter().map(|s| s.opened_by))
            .chain(voids.values().flat_map(|h| {
                h.0.iter()
                    .flat_map(|(r, d)| [Some(r.requested_by), d.as_ref().map(|d| d.decided_by)])
                    .flatten()
            }));
        let names = User::names(people.collect::<Vec<_>>()).await?;
        let owners = User::owner_ids().await?;
        let name = |id: &Uuid| names.get(id).cloned().unwrap_or_default();
        let phones = sales.iter().filter_map(|s| s.phone_id).chain(
            voids
                .values()
                .flat_map(|h| h.0.iter().filter_map(|(r, _)| r.phone_id)),
        );
        let devices = Phone::names(phones.collect::<Vec<_>>()).await?;
        let device = |id: Option<Uuid>| id.and_then(|id| devices.get(&id).cloned());
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);

        Ok(sales
            .into_iter()
            .filter_map(|sale| {
                let payment = payments.remove(&sale.id)?;
                let history = voids.remove(&sale.id).unwrap_or_default();
                let state = history.state();
                let shift = shifts.iter().find(|s| Some(s.id) == sale.shift_id);
                let closed_ms = shift.and_then(|s| s.closed_arrived_ms);
                let later = later.remove(&sale.id);
                let reachable = later.as_ref().is_some_and(|l| l.reachable)
                    || viewer.is_owner()
                    || (sale.recorded_by == viewer.id
                        && shift.is_some_and(|s| ShiftPolicy::reach(viewer, s).allowed()));
                Some(Self {
                    id: sale.id,
                    order: orders.remove(&sale.id),
                    key: sale.submit_key,
                    ts_ms: sale.ts_ms,
                    arrived_ms: sale.arrived_ms,
                    late: is_late(sale.ts_ms, sale.arrived_ms),
                    time_certain: sale.time_certain,
                    recorded_by: name(&sale.recorded_by),
                    by_owner: owners.contains(&sale.recorded_by),
                    place: shift.map(|s| PlaceInfo {
                        shift_id: s.id,
                        attendant: name(&s.opened_by),
                    }),
                    device: device(sale.phone_id),
                    payment,
                    owed: state != SaleState::Voided && later.as_ref().is_some_and(LaterSale::owed),
                    payments: later.map(|l| l.payments).unwrap_or_default(),
                    total: money(sale.total_minor),
                    lines: lines
                        .remove(&sale.id)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|l| (pictures.get(&l.item_id).cloned().unzip(), l))
                        .map(|((icon, colour), l)| SaleLineResource {
                            item_id: l.item_id,
                            icon,
                            colour,
                            item_name: l.item_name,
                            item_kind: l.item_kind,
                            quantity: l.quantity,
                            unit_price: money(l.unit_price_minor),
                            line_total: money(l.line_total_minor),
                        })
                        .collect(),
                    can_request_void: reachable
                        && matches!(state, SaleState::Recorded | SaleState::VoidRejected),
                    state,
                    voids: history
                        .0
                        .into_iter()
                        .map(|(r, d)| VoidInfo {
                            id: r.id,
                            reason: r.reason,
                            requested_by: name(&r.requested_by),
                            device: device(r.phone_id),
                            requested_ms: r.ts_ms,
                            arrived_ms: r.arrived_ms,
                            time_certain: r.time_certain,
                            after_close: d
                                .as_ref()
                                .zip(closed_ms)
                                .is_some_and(|(d, closed)| d.ts_ms > closed),
                            decision: d.map(|d| DecisionInfo {
                                by: name(&d.decided_by),
                                outcome: d.outcome,
                                note: d.note,
                                ts_ms: d.ts_ms,
                            }),
                        })
                        .collect(),
                })
            })
            .collect())
    }
}

/// `shifts` and the other ones that `sales` are in.
async fn with_missing(shifts: &[Shift], sales: &[Sale]) -> laravel::Result<Vec<Shift>> {
    let mut all = shifts.to_vec();
    let known = |id: &Uuid| shifts.iter().any(|s| s.id == *id);
    let missing: Vec<Uuid> = sales.iter().filter_map(|s| s.shift_id).collect();
    let missing: Vec<Uuid> = missing.into_iter().filter(|id| !known(id)).collect();
    if !missing.is_empty() {
        all.extend(
            Shift::query()
                .filter(Shift::id.is_in(missing))
                .get()
                .await?,
        );
    }
    Ok(all)
}
