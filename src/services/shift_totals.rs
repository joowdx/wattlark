//! What a shift took, from the money taken in it and its own sales (013 research R12, 014 R12).

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{PaymentMethodVersion, SaleState, Shift, ShiftTotals, VoidHistory};
use crate::services::money_taken::{self, Left, Taken};
use crate::services::shift_places::{self, Placed};

/// The totals of each of `shifts`, from one read of their sales, their money and their voids.
pub async fn of(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, ShiftTotals>> {
    let sales = shift_places::sales_of(shifts).await?;
    let taken = money_taken::in_shifts(shifts, &sales).await?;
    let ids: Vec<Uuid> = sales.iter().map(|p| p.sale.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let used = taken.iter().filter_map(Taken::version_id);
    let versions = PaymentMethodVersion::by_ids(used).await?;
    let mut totals: HashMap<Uuid, ShiftTotals> = HashMap::new();
    for shift in shifts {
        let mut t = ShiftTotals::default();
        for p in sales.iter().filter(|p| p.sale.shift_id == Some(shift.id)) {
            let state = voids.get(&p.sale.id).map(VoidHistory::state);
            count(&mut t, p, state.unwrap_or(SaleState::Recorded));
        }
        for money in taken.iter().filter(|m| m.shift == Some(shift.id)) {
            let version = money.version_id().and_then(|id| versions.get(&id));
            take(&mut t, shift, money, version);
        }
        settle(&mut t, shift);
        totals.insert(shift.id, t);
    }
    Ok(totals)
}

/// Adds the shift's sale `p`, whoever took its money.
fn count(t: &mut ShiftTotals, p: &Placed, state: SaleState) {
    match state {
        SaleState::Voided => t.voided_minor += p.sale.total_minor,
        SaleState::VoidPending => t.pending_count += 1,
        SaleState::Recorded | SaleState::VoidRejected => {}
    }
    if p.after_closing && state != SaleState::Voided {
        t.after_closing.count += 1;
    }
}

/// Adds `money`, taken by `version` or in cash.
fn take(t: &mut ShiftTotals, shift: &Shift, money: &Taken, version: Option<&PaymentMethodVersion>) {
    let amount = money.amount_minor();
    // Whether the server had it when it stored the closing figures.
    let since = |ms: i64| shift.closed_arrived_ms.is_some_and(|closed| ms > closed);
    let was_in = version.is_none()
        && !money.after_closing
        && money.paid_at_closing
        && !since(money.arrived_ms());
    let changes = &mut t.changes;
    match money.left {
        Some(Left::Voided(ms)) if was_in && since(ms) => {
            changes.voided_count += 1;
            changes.voided_minor += amount;
        }
        Some(Left::Undone(ms)) if was_in && since(ms) => {
            changes.undone_count += 1;
            changes.undone_minor += amount;
        }
        Some(_) => {}
        None if money.after_closing => {
            t.after_closing.count += i64::from(money.payment.is_some());
            match version {
                Some(version) => {
                    let methods = &mut t.after_closing.methods;
                    methods.add(version, money.ts_ms(), amount);
                }
                None => t.after_closing.cash_minor += amount,
            }
        }
        None => match version {
            Some(version) => t.methods.add(version, money.ts_ms(), amount),
            None => {
                if since(money.arrived_ms()) {
                    changes.late_count += 1;
                    changes.late_minor += amount;
                }
                t.cash_minor += amount;
                t.owner_cash_minor += if money.by_owner { amount } else { 0 };
            }
        },
    }
}

/// The expected cash: as stored at the closing, with what changed it since beside it.
fn settle(t: &mut ShiftTotals, shift: &Shift) {
    let now = shift.float_minor + t.cash_minor;
    t.expected_minor = shift.expected_minor.unwrap_or(now);
    t.difference_minor = shift.counted_minor.map(|c| c - t.expected_minor);
    let c = &mut t.changes;
    c.expected_now_minor = now;
    c.moved_minor = now - t.expected_minor - c.late_minor + c.voided_minor + c.undone_minor;
}
