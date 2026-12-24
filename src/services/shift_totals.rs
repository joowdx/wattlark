//! What a shift took when its records may arrive late (013 research R12). Stored rows never change:
//! the shift a sale counts in is worked out here from the times things were made.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use crate::models::{
    Payment, PaymentMethodVersion, Sale, SaleState, Shift, ShiftTotals, User, VoidHistory,
};

/// A sale with the shift it counts in: `sale.shift_id` is that shift, whatever is stored.
#[derive(Clone, Debug)]
pub struct Placed {
    pub sale: Sale,
    /// Made after that shift closed, with no other shift open: it is in none of its closing figures.
    pub after_closing: bool,
}

impl Shift {
    /// The time it closed, or the end of time.
    fn end_ms(&self) -> i64 {
        self.closed_ms.unwrap_or(i64::MAX)
    }
}

/// Where each of `sales` counts. `known` are read already, and stand in for what is stored of them:
/// a closing that is being worked out is not stored yet.
pub async fn place(sales: Vec<Sale>, known: &[Shift]) -> laravel::Result<Vec<Placed>> {
    let times = || sales.iter().map(|s| s.ts_ms);
    let (Some(first), Some(last)) = (times().min(), times().max()) else {
        return Ok(Vec::new());
    };
    let shops: HashSet<Uuid> = sales.iter().map(|s| s.shop_id).collect();
    let around = Shift::query()
        .filter(Shift::shop_id.is_in(shops))
        .filter(Shift::opened_ms.le(last))
        .filter(Shift::closed_ms.is_null() | Shift::closed_ms.ge(first))
        .get()
        .await?;
    let stored = Shift::query()
        .filter(Shift::id.is_in(sales.iter().filter_map(|s| s.shift_id)))
        .get()
        .await?;
    let mut shifts: Vec<Shift> = known.to_vec();
    for shift in around.into_iter().chain(stored) {
        if shifts.iter().all(|s| s.id != shift.id) {
            shifts.push(shift);
        }
    }
    shifts.sort_by_key(|s| (s.opened_ms, s.id));
    let owners = User::owner_ids().await?;
    Ok(sales
        .into_iter()
        .map(|sale| {
            let by_owner = owners.contains(&sale.recorded_by);
            place_one(sale, by_owner, &shifts)
        })
        .collect())
}

/// An attendant's sale stays in its shift. An owner's counts in the shift that was open when it was
/// made: normally the stored one, another when an opening or a closing arrived late. A sale of the same
/// moment as an opening was stored first.
fn place_one(mut sale: Sale, by_owner: bool, shifts: &[Shift]) -> Placed {
    let stored = shifts.iter().find(|s| Some(s.id) == sale.shift_id);
    let after_closing = stored.is_some_and(|s| sale.ts_ms > s.end_ms());
    if by_owner && (stored.is_none() || after_closing) {
        let open_then = shifts.iter().find(|s| {
            s.shop_id == sale.shop_id && s.opened_ms < sale.ts_ms && sale.ts_ms <= s.end_ms()
        });
        if let Some(shift) = open_then {
            sale.shift_id = Some(shift.id);
            return Placed {
                sale,
                after_closing: false,
            };
        }
    }
    Placed {
        sale,
        after_closing,
    }
}

/// `shop`'s sales that count in no shift, made from `from_ms` until `to_ms`, oldest first.
pub async fn no_shift(
    shop: Uuid,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
) -> laravel::Result<Vec<Sale>> {
    let mut sales = Sale::query()
        .filter(Sale::shop_id.eq(shop))
        .filter(Sale::shift_id.is_null());
    if let Some(from) = from_ms {
        sales = sales.filter(Sale::ts_ms.ge(from));
    }
    if let Some(to) = to_ms {
        sales = sales.filter(Sale::ts_ms.lt(to));
    }
    let sales = sales.order_by(Sale::ts_ms).order_by(Sale::id).get().await?;
    let placed = place(sales, &[]).await?.into_iter().map(|p| p.sale);
    Ok(placed.filter(|s| s.shift_id.is_none()).collect())
}

fn shops(shifts: &[Shift]) -> HashSet<Uuid> {
    shifts.iter().map(|s| s.shop_id).collect()
}

/// The sales that count in any of `shifts`, oldest first.
pub async fn sales_of(shifts: &[Shift]) -> laravel::Result<Vec<Placed>> {
    let mut sales = Sale::query()
        .filter(Sale::shift_id.is_in(shifts.iter().map(|s| s.id)))
        .get()
        .await?;
    if let Some(first) = shifts.iter().map(|s| s.opened_ms).min() {
        let last = shifts.iter().map(Shift::end_ms).max().unwrap_or(first);
        let seen: HashSet<Uuid> = sales.iter().map(|s| s.id).collect();
        let owners = Sale::query()
            .filter(Sale::shop_id.is_in(shops(shifts)))
            .filter(Sale::recorded_by.is_in(User::owner_ids().await?))
            .filter(Sale::ts_ms.ge(first))
            .filter(Sale::ts_ms.le(last))
            .get()
            .await?;
        sales.extend(owners.into_iter().filter(|s| !seen.contains(&s.id)));
    }
    let ids: HashSet<Uuid> = shifts.iter().map(|s| s.id).collect();
    let mut placed = place(sales, shifts).await?;
    placed.retain(|p| p.sale.shift_id.is_some_and(|id| ids.contains(&id)));
    placed.sort_by_key(|p| (p.sale.ts_ms, p.sale.arrived_ms, p.sale.id));
    Ok(placed)
}

/// The totals of each of `shifts`, from one read of their sales and their voids.
pub async fn of(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, ShiftTotals>> {
    let placed = sales_of(shifts).await?;
    let ids: Vec<Uuid> = placed.iter().map(|p| p.sale.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let versions = PaymentMethodVersion::of_sales(placed.iter().map(|p| &p.sale)).await?;
    let owners = User::owner_ids().await?;
    let none = VoidHistory::default();
    let mut totals: HashMap<Uuid, ShiftTotals> = HashMap::new();
    for shift in shifts {
        let mut t = ShiftTotals::default();
        for p in placed.iter().filter(|p| p.sale.shift_id == Some(shift.id)) {
            let by_owner = owners.contains(&p.sale.recorded_by);
            let history = voids.get(&p.sale.id).unwrap_or(&none);
            let version = p.sale.version_in(&versions);
            count(&mut t, shift, p, history, version, by_owner);
        }
        settle(&mut t, shift);
        totals.insert(shift.id, t);
    }
    Ok(totals)
}

/// Adds the sale `p`, paid by `version` or in cash.
fn count(
    t: &mut ShiftTotals,
    shift: &Shift,
    p: &Placed,
    history: &VoidHistory,
    version: Option<&PaymentMethodVersion>,
    by_owner: bool,
) {
    let sale = &p.sale;
    let cash = sale.payment == Payment::Cash;
    // Whether the server had the sale, or the void, when it stored the closing figures.
    let since = |ms: i64| shift.closed_arrived_ms.is_some_and(|closed| ms > closed);
    let changes = &mut t.changes;
    if history.state() == SaleState::Voided {
        t.voided_minor += sale.total_minor;
        let voided_since = history.approved_ms().is_some_and(since);
        if cash && !p.after_closing && voided_since && !since(sale.arrived_ms) {
            changes.voided_count += 1;
            changes.voided_minor += sale.total_minor;
        }
        return;
    }
    t.pending_count += i64::from(history.state() == SaleState::VoidPending);
    if p.after_closing {
        t.after_closing.count += 1;
        match version {
            Some(version) => {
                let methods = &mut t.after_closing.methods;
                methods.add(version, sale.ts_ms, sale.total_minor);
            }
            None => t.after_closing.cash_minor += sale.total_minor,
        }
        return;
    }
    if cash && since(sale.arrived_ms) {
        changes.late_count += 1;
        changes.late_minor += sale.total_minor;
    }
    match version {
        Some(version) => t.methods.add(version, sale.ts_ms, sale.total_minor),
        None => {
            t.cash_minor += sale.total_minor;
            if by_owner {
                t.owner_cash_minor += sale.total_minor;
            }
        }
    }
}

/// The expected cash: as stored at the closing, with what changed it since beside it.
fn settle(t: &mut ShiftTotals, shift: &Shift) {
    let now = shift.float_minor + t.cash_minor;
    t.expected_minor = shift.expected_minor.unwrap_or(now);
    t.difference_minor = shift.counted_minor.map(|c| c - t.expected_minor);
    t.changes.expected_now_minor = now;
    t.changes.moved_minor = now - t.expected_minor - t.changes.late_minor + t.changes.voided_minor;
}

/// The other shifts of the same shop that were open at the same time as each of `shifts`, the
/// first opened first. Two are only open at once when a tablet opened one without the server.
pub async fn overlaps(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, Vec<Shift>>> {
    let (Some(first), Some(last)) = (
        shifts.iter().map(|s| s.opened_ms).min(),
        shifts.iter().map(Shift::end_ms).max(),
    ) else {
        return Ok(HashMap::new());
    };
    let around = Shift::query()
        .filter(Shift::shop_id.is_in(shops(shifts)))
        .filter(Shift::opened_ms.lt(last))
        .filter(Shift::closed_ms.is_null() | Shift::closed_ms.gt(first))
        .order_by(Shift::opened_ms)
        .order_by(Shift::id)
        .get()
        .await?;
    let crossing = |shift: &Shift| {
        let others = around.iter().filter(|o| {
            o.id != shift.id
                && o.shop_id == shift.shop_id
                && o.opened_ms < shift.end_ms()
                && shift.opened_ms < o.end_ms()
        });
        others.cloned().collect()
    };
    Ok(shifts.iter().map(|s| (s.id, crossing(s))).collect())
}
