//! Which shift a sale or a payment counts in when records may arrive late (013 research R12). Stored
//! rows never change: it is worked out here from the times things were made.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use crate::models::{LaterPayment, Sale, Shift, User};

/// What decides the place of a sale or a payment.
#[derive(Clone, Copy)]
pub struct Spot {
    shop: Uuid,
    shift: Option<Uuid>,
    by: Uuid,
    ts_ms: i64,
}

impl From<&Sale> for Spot {
    fn from(sale: &Sale) -> Self {
        Self {
            shop: sale.shop_id,
            shift: sale.shift_id,
            by: sale.recorded_by,
            ts_ms: sale.ts_ms,
        }
    }
}

impl From<&LaterPayment> for Spot {
    fn from(payment: &LaterPayment) -> Self {
        Self {
            shop: payment.shop_id,
            shift: payment.shift_id,
            by: payment.user_id,
            ts_ms: payment.ts_ms,
        }
    }
}

/// A sale with the shift it counts in: `sale.shift_id` is that shift, whatever is stored.
#[derive(Clone, Debug)]
pub struct Placed {
    pub sale: Sale,
    /// Made after that shift closed, with no other shift open: it is in none of its closing figures.
    pub after_closing: bool,
}

/// The shifts that a set of sales and payments can be in, and who the owners are.
pub struct Places {
    shifts: Vec<Shift>,
    owners: HashSet<Uuid>,
}

impl Places {
    /// `known` are read already, and stand in for what is stored of them: a closing that is being
    /// worked out is not stored yet.
    pub async fn around(
        spots: impl IntoIterator<Item = Spot>,
        known: &[Shift],
    ) -> laravel::Result<Self> {
        let spots: Vec<Spot> = spots.into_iter().collect();
        let owners = User::owner_ids().await?;
        let mut shifts: Vec<Shift> = known.to_vec();
        let times = || spots.iter().map(|s| s.ts_ms);
        let (Some(first), Some(last)) = (times().min(), times().max()) else {
            return Ok(Self { shifts, owners });
        };
        let shops: HashSet<Uuid> = spots.iter().map(|s| s.shop).collect();
        let around = Shift::query()
            .filter(Shift::shop_id.is_in(shops))
            .filter(Shift::opened_ms.le(last))
            .filter(Shift::closed_ms.is_null() | Shift::closed_ms.ge(first))
            .get()
            .await?;
        let stored = Shift::query()
            .filter(Shift::id.is_in(spots.iter().filter_map(|s| s.shift)))
            .get()
            .await?;
        for shift in around.into_iter().chain(stored) {
            if shifts.iter().all(|s| s.id != shift.id) {
                shifts.push(shift);
            }
        }
        shifts.sort_by_key(|s| (s.opened_ms, s.id));
        Ok(Self { shifts, owners })
    }

    pub fn shift(&self, id: Option<Uuid>) -> Option<&Shift> {
        self.shifts.iter().find(|s| Some(s.id) == id)
    }

    pub fn by_owner(&self, user: Uuid) -> bool {
        self.owners.contains(&user)
    }

    /// The shift `spot` counts in, and whether it was made after that one closed. An attendant's
    /// stays in its shift. An owner's counts in the shift that was open when it was made: normally
    /// the stored one, another when an opening or a closing arrived late. A sale of the same moment
    /// as an opening was stored first.
    pub fn of(&self, spot: Spot) -> (Option<Uuid>, bool) {
        let stored = self.shift(spot.shift);
        let after_closing = stored.is_some_and(|s| spot.ts_ms > s.end_ms());
        if self.by_owner(spot.by) && (stored.is_none() || after_closing) {
            let open_then = self.shifts.iter().find(|s| {
                s.shop_id == spot.shop && s.opened_ms < spot.ts_ms && spot.ts_ms <= s.end_ms()
            });
            if let Some(shift) = open_then {
                return (Some(shift.id), false);
            }
        }
        (spot.shift, after_closing)
    }

    fn place(&self, mut sale: Sale) -> Placed {
        let (shift, after_closing) = self.of(Spot::from(&sale));
        sale.shift_id = shift;
        Placed {
            sale,
            after_closing,
        }
    }
}

/// Where each of `sales` counts; `known` as for [`Places::around`].
pub async fn place(sales: Vec<Sale>, known: &[Shift]) -> laravel::Result<Vec<Placed>> {
    let places = Places::around(sales.iter().map(Spot::from), known).await?;
    Ok(sales.into_iter().map(|sale| places.place(sale)).collect())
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

/// When an owner's sale or payment that is stored elsewhere can still count in one of `shifts`: from
/// the first opening to the last closing.
pub fn span(shifts: &[Shift]) -> Option<(i64, i64)> {
    let first = shifts.iter().map(|s| s.opened_ms).min()?;
    let last = shifts.iter().map(Shift::end_ms).max()?;
    Some((first, last))
}

/// The sales that count in any of `shifts`, oldest first.
pub async fn sales_of(shifts: &[Shift]) -> laravel::Result<Vec<Placed>> {
    let Some((first, last)) = span(shifts) else {
        return Ok(Vec::new());
    };
    let ids: HashSet<Uuid> = shifts.iter().map(|s| s.id).collect();
    let mut sales = Sale::query()
        .filter(Sale::shift_id.is_in(ids.iter().copied()))
        .get()
        .await?;
    let seen: HashSet<Uuid> = sales.iter().map(|s| s.id).collect();
    let owners = Sale::query()
        .filter(Sale::shop_id.is_in(shops(shifts)))
        .filter(Sale::recorded_by.is_in(User::owner_ids().await?))
        .filter(Sale::ts_ms.ge(first))
        .filter(Sale::ts_ms.le(last))
        .get()
        .await?;
    sales.extend(owners.into_iter().filter(|s| !seen.contains(&s.id)));
    let mut placed = place(sales, shifts).await?;
    placed.retain(|p| p.sale.shift_id.is_some_and(|id| ids.contains(&id)));
    placed.sort_by_key(|p| (p.sale.ts_ms, p.sale.arrived_ms, p.sale.id));
    Ok(placed)
}

/// The other shifts of the same shop that were open at the same time as each of `shifts`, the
/// first opened first. Two are only open at once when a tablet opened one without the server.
pub async fn overlaps(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, Vec<Shift>>> {
    let Some((first, last)) = span(shifts) else {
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
