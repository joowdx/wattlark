use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::{MoneyResource, SalePaymentResource};
use crate::actions::is_late;
use crate::models::{
    CatalogueItem, ItemKind, Machine, Outcome, PaymentCode, PaymentMethodVersion, Phone, Sale,
    SaleLine, SaleState, Shift, ShiftPolicy, User, VoidHistory,
};
use crate::support::Money;
use crate::support::payment_qr::{self, banks};

#[derive(Clone, Debug, Serialize)]
pub struct MachineRef {
    pub id: Uuid,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SaleLineResource {
    pub item_id: Uuid,
    pub item_name: String,
    pub item_kind: ItemKind,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub machine: Option<MachineRef>,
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
    pub total: MoneyResource,
    pub lines: Vec<SaleLineResource>,
    pub state: SaleState,
    pub voids: Vec<VoidInfo>,
    pub can_request_void: bool,
}

impl SaleResource {
    /// `sales`, whose shifts are among `shifts`, with their lines, machines, voids and names.
    /// `viewer` decides `can_request_void`: a sale with no pending or approved void, within the
    /// viewer's reach (003 research R12) and, for an attendant, their own (011 AS1-7).
    pub async fn many(
        sales: Vec<Sale>,
        shifts: &[Shift],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
        for line in SaleLine::query()
            .filter(SaleLine::sale_id.is_in(ids.iter().copied()))
            .order_by(SaleLine::line_no)
            .get()
            .await?
        {
            lines.entry(line.sale_id).or_default().push(line);
        }
        let machines: HashMap<Uuid, String> = Machine::query()
            .filter(Machine::id.is_in(lines.values().flatten().filter_map(|l| l.machine_id)))
            .get()
            .await?
            .into_iter()
            .map(|m| (m.id, m.name))
            .collect();
        let mut payments = SalePaymentResource::many(&sales, currency).await?;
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
                let reachable = viewer.is_owner()
                    || (sale.recorded_by == viewer.id
                        && shift.is_some_and(|s| ShiftPolicy::reach(viewer, s).allowed()));
                Some(Self {
                    id: sale.id,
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
                            machine: l.machine_id.map(|id| MachineRef {
                                id,
                                name: machines.get(&id).cloned().unwrap_or_default(),
                            }),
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

/// What a sale's customer was shown to pay to (015 contracts/owner-web.md "Method sales").
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum AccountRef {
    Code {
        /// Its name, or the code of a bank we have none for.
        bank: String,
        end: String,
    },
    Number {
        number: String,
    },
}

impl AccountRef {
    fn new(version: &PaymentMethodVersion, codes: &HashMap<Uuid, PaymentCode>) -> Option<Self> {
        let Some(code) = version.code_id else {
            let number = version.number.clone()?;
            return Some(Self::Number { number });
        };
        let code = codes.get(&code)?;
        let bank = banks::suggested_name(&code.bank_id).unwrap_or(&code.bank_id);
        Some(Self::Code {
            bank: bank.to_owned(),
            end: payment_qr::account_end(&code.account).to_owned(),
        })
    }
}

/// A sale in the list behind a method's total.
#[derive(Clone, Debug, Serialize)]
pub struct MethodSaleResource {
    #[serde(flatten)]
    pub sale: SaleResource,
    pub account: Option<AccountRef>,
}

impl MethodSaleResource {
    pub async fn many(
        sales: Vec<Sale>,
        shifts: &[Shift],
        viewer: &User,
        currency: &str,
    ) -> laravel::Result<Vec<Self>> {
        let versions = PaymentMethodVersion::of_sales(&sales).await?;
        let codes = PaymentCode::of_versions(versions.values()).await?;
        let accounts: Vec<Option<AccountRef>> = sales
            .iter()
            .map(|sale| AccountRef::new(sale.version_in(&versions)?, &codes))
            .collect();
        let sales = SaleResource::many(sales, shifts, viewer, currency).await?;
        let rows = sales.into_iter().zip(accounts);
        Ok(rows.map(|(sale, account)| Self { sale, account }).collect())
    }
}
