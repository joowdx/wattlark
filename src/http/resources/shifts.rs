use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::{MethodTotalResource, MoneyResource};
use crate::models::{
    Event, EventKind, NoShiftDay, Phone, Shift, ShiftMethodTotal, ShiftTotals, User,
};
use crate::services::method_totals::MethodTotals;
use crate::services::shift_totals;
use crate::services::tablet_contact::{self, Absence};
use crate::support::Money;

/// A shift and what it took (003 contracts/ui-props.md `ShiftSummary`).
#[derive(Debug, Serialize)]
pub struct ShiftSummary {
    pub id: Uuid,
    pub attendant: String,
    pub opened_ms: i64,
    pub opened_arrived_ms: i64,
    pub opened_certain: bool,
    pub closed_ms: Option<i64>,
    pub closed_arrived_ms: Option<i64>,
    pub closed_certain: Option<bool>,
    pub closed_by: Option<String>,
    /// The phones that opened and closed it; none when done on the web.
    pub opened_device: Option<String>,
    pub closed_device: Option<String>,
    pub age_ms: Option<i64>,
    pub float: MoneyResource,
    pub cash: MoneyResource,
    /// What it had taken when it was closed, as stored then: with the float this gives `expected`.
    pub cash_at_closing: Option<MoneyResource>,
    /// The part of `cash` the owner recorded; none when there is none.
    pub owner_cash: Option<MoneyResource>,
    /// What each payment method used took.
    pub methods: Vec<MethodTotalResource>,
    /// The same as stored at the closing, like `cash_at_closing`.
    pub methods_at_closing: Option<Vec<MethodTotalResource>>,
    /// By method, with the sales made after the closing, to add shifts up.
    #[serde(skip)]
    pub took: MethodTotals,
    pub voided: MoneyResource,
    pub pending_count: i64,
    pub expected: MoneyResource,
    pub counted: Option<MoneyResource>,
    pub difference: Option<MoneyResource>,
    /// What changed the expected cash since the closing; none when nothing did.
    pub adjustment: Option<AdjustmentInfo>,
    pub after_closing: AfterClosingInfo,
    /// The shifts open at the same time (013 AS6-3).
    pub overlaps: Vec<OverlapInfo>,
    /// When its tablets were away from the server, in time order.
    pub offline: Vec<OfflineInfo>,
    pub clock_flag: bool,
}

/// 013 contracts/owner-web.md: the lines from the expected cash at closing to the one now.
#[derive(Debug, Serialize)]
pub struct AdjustmentInfo {
    pub late_count: i64,
    pub late: MoneyResource,
    pub voided_count: i64,
    pub voided: MoneyResource,
    /// The owner's sales that turned out to belong to this shift (or, below zero, to another).
    pub moved: Option<MoneyResource>,
    pub expected_now: MoneyResource,
    pub difference_now: Option<MoneyResource>,
}

/// Sales made after the shift closed; in none of its other figures.
#[derive(Debug, Serialize)]
pub struct AfterClosingInfo {
    pub count: i64,
    pub cash: MoneyResource,
    pub methods: Vec<MethodTotalResource>,
}

#[derive(Debug, Serialize)]
pub struct OverlapInfo {
    pub id: Uuid,
    pub attendant: String,
    pub from_ms: i64,
    /// None while both are open.
    pub to_ms: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct OfflineInfo {
    pub device: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub late_sales: i64,
}

/// What summaries show beside the shift: names, the shifts at the same time and offline tablets.
struct Named<'a> {
    people: HashMap<Uuid, String>,
    devices: HashMap<Uuid, String>,
    overlaps: HashMap<Uuid, Vec<Shift>>,
    absences: HashMap<Uuid, Vec<Absence>>,
    /// What each method had taken at the closing.
    stored: HashMap<Uuid, Vec<ShiftMethodTotal>>,
    currency: &'a str,
}

impl ShiftSummary {
    fn new(
        shift: &Shift,
        totals: ShiftTotals,
        named: &Named,
        now_ms: i64,
        clock_flag: bool,
    ) -> Self {
        let money = |minor: i64| MoneyResource::new(Money(minor), named.currency);
        let name = |id: &Uuid| named.people.get(id).cloned().unwrap_or_default();
        let device = |id: Option<Uuid>| id.and_then(|id| named.devices.get(&id).cloned());
        let adjustment = totals.adjustment().map(|a| AdjustmentInfo {
            late_count: a.late_count,
            late: money(a.late_minor),
            voided_count: a.voided_count,
            voided: money(a.voided_minor),
            moved: (a.moved_minor != 0).then(|| money(a.moved_minor)),
            expected_now: money(a.expected_now_minor),
            difference_now: shift.counted_minor.map(|c| money(c - a.expected_now_minor)),
        });
        let away = named.absences.get(&shift.id).into_iter().flatten();
        let others = named.overlaps.get(&shift.id).into_iter().flatten();
        let methods = |totals: &MethodTotals| MethodTotalResource::many(totals, named.currency);
        let stored = named.stored.get(&shift.id).map_or(&[][..], Vec::as_slice);
        let mut took = totals.methods.clone();
        took.merge(&totals.after_closing.methods);
        Self {
            id: shift.id,
            attendant: name(&shift.opened_by),
            opened_ms: shift.opened_ms,
            opened_arrived_ms: shift.opened_arrived_ms,
            opened_certain: shift.opened_certain,
            closed_ms: shift.closed_ms,
            closed_arrived_ms: shift.closed_arrived_ms,
            closed_certain: shift.closed_certain,
            closed_by: shift.closed_by.as_ref().map(name),
            opened_device: device(shift.opened_phone_id),
            closed_device: device(shift.closed_phone_id),
            age_ms: shift.is_open().then(|| (now_ms - shift.opened_ms).max(0)),
            float: money(shift.float_minor),
            cash: money(totals.cash_minor),
            cash_at_closing: shift.expected_minor.map(|e| money(e - shift.float_minor)),
            owner_cash: (totals.owner_cash_minor > 0).then(|| money(totals.owner_cash_minor)),
            methods: methods(&totals.methods),
            methods_at_closing: (!shift.is_open())
                .then(|| MethodTotalResource::stored(stored, named.currency)),
            took,
            voided: money(totals.voided_minor),
            pending_count: totals.pending_count,
            expected: money(totals.expected_minor),
            counted: shift.counted_minor.map(money),
            difference: totals.difference_minor.map(money),
            adjustment,
            after_closing: AfterClosingInfo {
                count: totals.after_closing.count,
                cash: money(totals.after_closing.cash_minor),
                methods: methods(&totals.after_closing.methods),
            },
            overlaps: others
                .map(|o| OverlapInfo {
                    id: o.id,
                    attendant: name(&o.opened_by),
                    from_ms: shift.opened_ms.max(o.opened_ms),
                    to_ms: [shift.closed_ms, o.closed_ms].into_iter().flatten().min(),
                })
                .collect(),
            offline: away
                .map(|a| OfflineInfo {
                    device: device(Some(a.phone_id)).unwrap_or_default(),
                    from_ms: a.from_ms,
                    to_ms: a.to_ms,
                    late_sales: a.late_sales,
                })
                .collect(),
            clock_flag,
        }
    }

    /// Summaries of `shifts`, with their totals and names read in a few queries. A shift is flagged
    /// when the shop's wall clock was adjusted while it was open (003 AS4-1).
    pub async fn many(shifts: &[Shift], currency: &str, now_ms: i64) -> laravel::Result<Vec<Self>> {
        let mut totals = Shift::totals(shifts).await?;
        let overlaps = shift_totals::overlaps(shifts).await?;
        let absences = tablet_contact::absences(shifts).await?;
        let people: Vec<Uuid> = shifts
            .iter()
            .flat_map(|s| [Some(s.opened_by), s.closed_by])
            .flatten()
            .chain(overlaps.values().flatten().map(|s| s.opened_by))
            .collect();
        let phones: Vec<Uuid> = shifts
            .iter()
            .flat_map(|s| [s.opened_phone_id, s.closed_phone_id])
            .flatten()
            .chain(absences.values().flatten().map(|a| a.phone_id))
            .collect();
        let named = Named {
            people: User::names(people).await?,
            devices: Phone::names(phones).await?,
            overlaps,
            absences,
            stored: ShiftMethodTotal::of_shifts(shifts.iter().map(|s| s.id)).await?,
            currency,
        };
        let adjusted = Event::query()
            .filter(Event::shop_id.is_in(shifts.iter().map(|s| s.shop_id)))
            .filter(Event::kind.eq(EventKind::ClockAdjusted))
            .get()
            .await?;
        Ok(shifts
            .iter()
            .map(|s| {
                let t = totals.remove(&s.id).unwrap_or_default();
                let end = s.closed_ms.unwrap_or(now_ms);
                let flag = adjusted
                    .iter()
                    .any(|e| e.shop_id == s.shop_id && (s.opened_ms..=end).contains(&e.started_ms));
                Self::new(s, t, &named, now_ms, flag)
            })
            .collect())
    }
}

/// One row of Shifts for an owner's sales of a day with no shift open (011 contracts/ui-props.md).
#[derive(Debug, Serialize)]
pub struct NoShiftRow {
    pub date: String,
    pub owner_id: Uuid,
    pub owner: String,
    pub sales: i64,
    pub cash: MoneyResource,
    pub methods: Vec<MethodTotalResource>,
    #[serde(skip)]
    pub took: MethodTotals,
    pub voided: MoneyResource,
    pub last_ms: i64,
}

impl NoShiftRow {
    pub async fn many(days: Vec<NoShiftDay>, currency: &str) -> laravel::Result<Vec<Self>> {
        let owners: Vec<Uuid> = days.iter().map(|d| d.owner).collect();
        let names = User::names(owners).await?;
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        Ok(days
            .into_iter()
            .map(|d| Self {
                owner: names.get(&d.owner).cloned().unwrap_or_default(),
                owner_id: d.owner,
                date: d.date,
                sales: d.sales,
                cash: money(d.cash_minor),
                methods: MethodTotalResource::many(&d.methods, currency),
                took: d.methods,
                voided: money(d.voided_minor),
                last_ms: d.last_ms,
            })
            .collect())
    }
}
