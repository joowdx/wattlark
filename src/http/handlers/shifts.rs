//! A shop's shifts: the owner lists them with their totals and opens one to see every sale (003
//! AS4-1 to AS4-4). Attendants open them from the app (011 AS1-8).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::requests::days::{Refused, local_days};
use crate::http::requests::shifts::ShiftFilter;
use crate::http::resources::{
    EarlierPayment, MethodTotalResource, MoneyResource, NoShiftRow, SaleResource, ShiftSummary,
    VoidInfo,
};
use crate::models::{NoShiftDay, Shift, Shop, User};
use crate::services::Clock;
use crate::services::method_totals::MethodTotals;
use crate::services::money_taken;
use crate::services::sales_periods::SalesPeriod;
use crate::services::shift_places::{self, Placed};
use crate::support::Money;

pub async fn index(
    shop: Shop,
    clock: Inject<dyn Clock>,
    Query(filters): Query<ShiftFilter>,
) -> laravel::Result<Page> {
    let blank = String::new();
    let from = filters.from.as_ref().unwrap_or(&blank);
    let to = filters.to.as_ref().unwrap_or(&blank);
    let (period, fields) = match local_days(from, to).await? {
        Ok(days) => {
            let period = SalesPeriod::load(&shop, days, filters.attendant()).await?;
            (period, Refused::new())
        }
        Err(refused) => (SalesPeriod::default(), refused),
    };
    let summaries = ShiftSummary::many(&period.shifts, &shop.currency, clock.wall_ms()).await?;
    let days = NoShiftDay::of(&period.no_shift, &shop.time_zone).await?;
    let no_shift = NoShiftRow::many(days, &shop.currency).await?;
    let totals = totals(&summaries, &no_shift, &shop.currency);
    let attendants: Vec<_> = User::query()
        .order_by(User::username)
        .get()
        .await?
        .into_iter()
        .filter(|u| u.is_attendant() && u.shop_id == Some(shop.id))
        .map(|u| json!({ "id": u.id, "username": u.username }))
        .collect();
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = inertia::render(
        "Shifts/Index",
        props! { filters, fields, attendants, shifts => summaries, no_shift, totals },
    );
    Ok(page.with_status(status))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    shift: Shift,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Page> {
    let shop = Shop::find(shift.shop_id).await?.or_abort(404)?;
    let shifts = [shift];
    let summary = ShiftSummary::many(&shifts, &shop.currency, clock.wall_ms()).await?;
    let placed = shift_places::sales_of(&shifts).await?;
    let taken = money_taken::in_shifts(&shifts, &placed).await?;
    let earlier = EarlierPayment::among(&taken, &user, &shop.currency).await?;
    let not_paid = money_taken::not_paid(&shifts[0], &placed).await?;
    let not_paid = SaleResource::many(not_paid, &shifts, &user, &shop.currency).await?;
    let (after, within): (Vec<_>, Vec<_>) = placed.into_iter().partition(|p| p.after_closing);
    let rows = |placed: Vec<Placed>| placed.into_iter().map(|p| p.sale).collect();
    let sales = SaleResource::many(rows(within), &shifts, &user, &shop.currency).await?;
    let after_closing = SaleResource::many(rows(after), &shifts, &user, &shop.currency).await?;
    let pending_at_close: Vec<VoidInfo> = match shifts[0].closed_ms {
        Some(closed) => sales
            .iter()
            .flat_map(|s| &s.voids)
            .filter(|v| {
                v.requested_ms <= closed && v.decision.as_ref().is_none_or(|d| d.ts_ms > closed)
            })
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    Ok(inertia::render(
        "Shifts/Show",
        props! {
            shift => summary.into_iter().next(),
            sales,
            after_closing,
            pending_at_close,
            not_paid,
            earlier,
            can_close => shifts[0].is_open(),
            time_zone => shop.time_zone,
        },
    ))
}

/// The listed shifts added up, with the money taken when none was open; counted and difference only
/// over the closed ones, null if none.
fn totals(shifts: &[ShiftSummary], no_shift: &[NoShiftRow], currency: &str) -> serde_json::Value {
    let money = |minor: i64| MoneyResource::new(Money(minor), currency);
    let sum = |f: fn(&ShiftSummary) -> i64| money(shifts.iter().map(f).sum());
    let taken = |f: fn(&ShiftSummary) -> i64, g: fn(&NoShiftRow) -> i64| {
        money(shifts.iter().map(f).chain(no_shift.iter().map(g)).sum())
    };
    let mut methods = MethodTotals::default();
    for took in shifts
        .iter()
        .map(|s| &s.took)
        .chain(no_shift.iter().map(|n| &n.took))
    {
        methods.merge(took);
    }
    let closed = |f: fn(&ShiftSummary) -> Option<i64>| {
        shifts.iter().filter_map(f).reduce(|a, b| a + b).map(money)
    };
    json!({
        "float": sum(|s| s.float.minor),
        "cash": taken(|s| s.cash.minor + s.after_closing.cash.minor, |n| n.cash.minor),
        "methods": MethodTotalResource::many(&methods, currency),
        "voided": taken(|s| s.voided.minor, |n| n.voided.minor),
        "expected": sum(|s| s.expected.minor),
        "counted": closed(|s| s.counted.as_ref().map(|m| m.minor)),
        "difference": closed(|s| s.difference.as_ref().map(|m| m.minor)),
    })
}
