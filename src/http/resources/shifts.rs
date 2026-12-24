use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{Event, EventKind, NoShiftDay, Shift, ShiftTotals};
use crate::support::Money;

/// A shift and what it took (003 contracts/ui-props.md `ShiftSummary`).
#[derive(Debug, Serialize)]
pub struct ShiftSummary {
    pub id: Uuid,
    pub attendant: String,
    pub opened_ms: i64,
    pub closed_ms: Option<i64>,
    pub closed_by: Option<String>,
    /// The phones that opened and closed it; none when done on the web.
    pub opened_device: Option<String>,
    pub closed_device: Option<String>,
    pub age_ms: Option<i64>,
    pub float: MoneyResource,
    pub cash: MoneyResource,
    /// The part of `cash` the owner recorded; none when there is none.
    pub owner_cash: Option<MoneyResource>,
    pub gcash: MoneyResource,
    pub voided: MoneyResource,
    pub pending_count: i64,
    pub expected: MoneyResource,
    pub counted: Option<MoneyResource>,
    pub difference: Option<MoneyResource>,
    pub adjustment: Option<MoneyResource>,
    pub clock_flag: bool,
}

impl ShiftSummary {
    pub fn new(
        shift: &Shift,
        totals: ShiftTotals,
        names: &HashMap<Uuid, String>,
        devices: &HashMap<Uuid, String>,
        currency: &str,
        now_ms: i64,
        clock_flag: bool,
    ) -> Self {
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        let name = |id: &Uuid| names.get(id).cloned().unwrap_or_default();
        let device = |id: Option<Uuid>| id.and_then(|id| devices.get(&id).cloned());
        Self {
            id: shift.id,
            attendant: name(&shift.opened_by),
            opened_ms: shift.opened_ms,
            closed_ms: shift.closed_ms,
            closed_by: shift.closed_by.as_ref().map(name),
            opened_device: device(shift.opened_phone_id),
            closed_device: device(shift.closed_phone_id),
            age_ms: shift.is_open().then(|| (now_ms - shift.opened_ms).max(0)),
            float: money(shift.float_minor),
            cash: money(totals.cash_minor),
            owner_cash: (totals.owner_cash_minor > 0).then(|| money(totals.owner_cash_minor)),
            gcash: money(totals.gcash_minor),
            voided: money(totals.voided_minor),
            pending_count: totals.pending_count,
            expected: money(totals.expected_minor),
            counted: shift.counted_minor.map(money),
            difference: totals.difference_minor.map(money),
            adjustment: totals.adjustment_minor.map(money),
            clock_flag,
        }
    }

    /// Summaries of `shifts`, with their totals and names read in a few queries. A shift is flagged
    /// when the shop's wall clock was adjusted while it was open (003 AS4-1).
    pub async fn many(shifts: &[Shift], currency: &str, now_ms: i64) -> laravel::Result<Vec<Self>> {
        let totals = Shift::totals(shifts).await?;
        let people: Vec<Uuid> = shifts
            .iter()
            .flat_map(|s| [Some(s.opened_by), s.closed_by])
            .flatten()
            .collect();
        let names = crate::models::User::names(people).await?;
        let phones = shifts
            .iter()
            .flat_map(|s| [s.opened_phone_id, s.closed_phone_id])
            .flatten();
        let devices = crate::models::Phone::names(phones.collect::<Vec<_>>()).await?;
        let adjusted = Event::query()
            .filter(Event::shop_id.is_in(shifts.iter().map(|s| s.shop_id)))
            .filter(Event::kind.eq(EventKind::ClockAdjusted))
            .get()
            .await?;
        Ok(shifts
            .iter()
            .map(|s| {
                let t = totals.get(&s.id).copied().unwrap_or_default();
                let end = s.closed_ms.unwrap_or(now_ms);
                let flag = adjusted
                    .iter()
                    .any(|e| e.shop_id == s.shop_id && (s.opened_ms..=end).contains(&e.started_ms));
                Self::new(s, t, &names, &devices, currency, now_ms, flag)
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
    pub gcash: MoneyResource,
    pub voided: MoneyResource,
    pub last_ms: i64,
}

impl NoShiftRow {
    pub async fn many(days: Vec<NoShiftDay>, currency: &str) -> laravel::Result<Vec<Self>> {
        let owners: Vec<Uuid> = days.iter().map(|d| d.owner).collect();
        let names = crate::models::User::names(owners).await?;
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        Ok(days
            .into_iter()
            .map(|d| Self {
                owner: names.get(&d.owner).cloned().unwrap_or_default(),
                owner_id: d.owner,
                date: d.date,
                sales: d.sales,
                cash: money(d.cash_minor),
                gcash: money(d.gcash_minor),
                voided: money(d.voided_minor),
                last_ms: d.last_ms,
            })
            .collect())
    }
}
