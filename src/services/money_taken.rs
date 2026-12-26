//! Which money was taken, when, by whom and in which shift (014 research R10): the one source of every
//! total. A sale paid at once is money taken at the sale; one paid later, by its payment.

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::models::{LaterPayment, Payment, Payments, Sale, Shift, UndoHistory, User, VoidHistory};
use crate::services::shift_places::{self, Placed, Places, Spot};

/// Why money counts nowhere now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    /// The void of its sale was approved.
    Voided(i64),
    /// The payment was taken back.
    Undone(i64),
    /// Another payment for the same sale was made first (research R11).
    Double,
}

/// Money taken for a sale.
#[derive(Clone, Debug)]
pub struct Taken {
    /// `sale.shift_id` is the shift the sale counts in, which need not be the one that took the money.
    pub sale: Sale,
    /// None for a sale paid at once.
    pub payment: Option<LaterPayment>,
    /// The shift that took it.
    pub shift: Option<Uuid>,
    /// Taken after that shift closed: in none of its closing figures.
    pub after_closing: bool,
    pub by_owner: bool,
    pub left: Option<Left>,
    /// A payment that paid its sale when the shift closed, or would now while it is open; true for a
    /// sale paid at once.
    pub paid_at_closing: bool,
}

impl Taken {
    /// Of the payment, or of the sale when it was paid at once.
    pub fn id(&self) -> Uuid {
        self.payment.as_ref().map_or(self.sale.id, |p| p.id)
    }

    pub fn counts(&self) -> bool {
        self.left.is_none()
    }

    pub fn by(&self) -> Uuid {
        self.payment
            .as_ref()
            .map_or(self.sale.recorded_by, |p| p.user_id)
    }

    pub fn ts_ms(&self) -> i64 {
        self.payment.as_ref().map_or(self.sale.ts_ms, |p| p.ts_ms)
    }

    pub fn arrived_ms(&self) -> i64 {
        self.payment
            .as_ref()
            .map_or(self.sale.arrived_ms, |p| p.arrived_ms)
    }

    /// The version of the method it was paid by; None for cash.
    pub fn version_id(&self) -> Option<Uuid> {
        match &self.payment {
            Some(payment) => payment.payment_version_id,
            None => self.sale.payment_version_id,
        }
    }

    pub const fn amount_minor(&self) -> i64 {
        // A payment is always of the whole sale.
        self.sale.total_minor
    }

    fn at_once(placed: Placed, voids: &HashMap<Uuid, VoidHistory>, by_owner: bool) -> Self {
        let voided = voids
            .get(&placed.sale.id)
            .and_then(VoidHistory::approved_ms);
        Self {
            shift: placed.sale.shift_id,
            sale: placed.sale,
            payment: None,
            after_closing: placed.after_closing,
            by_owner,
            left: voided.map(Left::Voided),
            paid_at_closing: true,
        }
    }
}

/// The money taken in any of `shifts`, the first taken first, with what left them since.
pub async fn in_shifts(shifts: &[Shift], sales: &[Placed]) -> laravel::Result<Vec<Taken>> {
    let ids: HashSet<Uuid> = shifts.iter().map(|s| s.id).collect();
    let mut payments = LaterPayment::query()
        .filter(LaterPayment::shift_id.is_in(ids.iter().copied()))
        .get()
        .await?;
    if let Some((first, last)) = shift_places::span(shifts) {
        let seen: HashSet<Uuid> = payments.iter().map(|p| p.id).collect();
        let shops: HashSet<Uuid> = shifts.iter().map(|s| s.shop_id).collect();
        let owners = LaterPayment::query()
            .filter(LaterPayment::shop_id.is_in(shops))
            .filter(LaterPayment::user_id.is_in(User::owner_ids().await?))
            .filter(LaterPayment::ts_ms.ge(first))
            .filter(LaterPayment::ts_ms.le(last))
            .get()
            .await?;
        payments.extend(owners.into_iter().filter(|p| !seen.contains(&p.id)));
    }
    let mut taken = of(sales.to_vec(), payments, shifts).await?;
    taken.retain(|t| t.shift.is_some_and(|id| ids.contains(&id)));
    Ok(taken)
}

/// The money taken in `shop` with no shift, from `from_ms` until `to_ms`, the first taken first.
/// `sales` are those made then with no shift.
pub async fn no_shift(
    shop: Uuid,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
    sales: &[Sale],
) -> laravel::Result<Vec<Taken>> {
    let mut payments = LaterPayment::query()
        .filter(LaterPayment::shop_id.eq(shop))
        .filter(LaterPayment::shift_id.is_null());
    if let Some(from) = from_ms {
        payments = payments.filter(LaterPayment::ts_ms.ge(from));
    }
    if let Some(to) = to_ms {
        payments = payments.filter(LaterPayment::ts_ms.lt(to));
    }
    let placed = sales.iter().cloned().map(|sale| Placed {
        sale,
        after_closing: false,
    });
    let mut taken = of(placed.collect(), payments.get().await?, &[]).await?;
    taken.retain(|t| t.shift.is_none());
    Ok(taken)
}

async fn of(
    sales: Vec<Placed>,
    payments: Vec<LaterPayment>,
    known: &[Shift],
) -> laravel::Result<Vec<Taken>> {
    let mut paid: HashMap<Uuid, Sale> = Sale::query()
        .filter(Sale::id.is_in(payments.iter().map(|p| p.sale_id)))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.id, s))
        .collect();
    let spots = || payments.iter().map(Spot::from);
    let places = Places::around(paid.values().map(Spot::from).chain(spots()), known).await?;
    for sale in paid.values_mut() {
        (sale.shift_id, _) = places.of(Spot::from(&*sale));
    }
    let at_once = |p: &Placed| p.sale.payment != Payment::Later;
    let sales = sales.into_iter().filter(at_once);
    let sales: Vec<Placed> = sales.collect();
    let ids = sales.iter().map(|p| p.sale.id).chain(paid.keys().copied());
    let voids = VoidHistory::of(&ids.collect::<Vec<_>>()).await?;
    let history = Payments::of(paid.keys().copied()).await?;

    let mut taken: Vec<Taken> = Vec::with_capacity(sales.len() + payments.len());
    for placed in sales {
        let by_owner = places.by_owner(placed.sale.recorded_by);
        taken.push(Taken::at_once(placed, &voids, by_owner));
    }
    for payment in payments {
        let (Some(sale), Some(all)) = (paid.get(&payment.sale_id), history.get(&payment.sale_id))
        else {
            continue;
        };
        let (shift, after_closing) = places.of(Spot::from(&payment));
        let voided = voids.get(&sale.id).and_then(VoidHistory::approved_ms);
        let took = places.shift(shift);
        let at_closing = took.map_or_else(|| all.counted(), |s| all.counted_at_closing(s));
        taken.push(Taken {
            sale: sale.clone(),
            shift,
            after_closing,
            by_owner: places.by_owner(payment.user_id),
            left: left(&payment, all, voided),
            paid_at_closing: at_closing.is_some_and(|p| p.id == payment.id),
            payment: Some(payment),
        });
    }
    taken.sort_by_key(|t| (t.ts_ms(), t.arrived_ms(), t.sale.id));
    Ok(taken)
}

/// The payments of `shop` that count nowhere, each with why. The key is that of the payment, or of the
/// sale when it was paid at once.
pub async fn left_out(shop: Uuid) -> laravel::Result<HashMap<Uuid, Left>> {
    let doubtful: Vec<(Uuid,)> = db::query!(
        "SELECT r.sale_id FROM void_decisions d JOIN void_requests r ON r.id = d.request_id
         WHERE d.shop_id = {shop} AND d.outcome = 'approve'
         UNION
         SELECT p.sale_id FROM payment_undo_decisions d
         JOIN payment_undo_requests r ON r.id = d.request_id
         JOIN later_payments p ON p.id = r.payment_id OR p.with_id = r.payment_id
         WHERE d.shop_id = {shop} AND d.outcome = 'approve'
         UNION
         SELECT sale_id FROM later_payments WHERE shop_id = {shop}
         GROUP BY sale_id HAVING count(*) > 1"
    )
    .select_as()
    .await?;
    let doubtful: Vec<Uuid> = doubtful.into_iter().map(|(sale,)| sale).collect();
    let voids = VoidHistory::of(&doubtful).await?;
    let payments = Payments::of(doubtful.iter().copied()).await?;
    let mut out = HashMap::new();
    for sale in doubtful {
        let voided = voids.get(&sale).and_then(VoidHistory::approved_ms);
        let Some(all) = payments.get(&sale) else {
            out.extend(voided.map(|ms| (sale, Left::Voided(ms))));
            continue;
        };
        let why =
            |(payment, _): &(LaterPayment, _)| Some((payment.id, left(payment, all, voided)?));
        out.extend(all.0.iter().filter_map(why));
    }
    Ok(out)
}

/// Whichever took the money back first is why it left.
fn left(payment: &LaterPayment, all: &Payments, voided: Option<i64>) -> Option<Left> {
    let undone = all.undo_of(payment.id).and_then(UndoHistory::undone_ms);
    match (undone, voided) {
        (Some(undone), Some(voided)) if voided < undone => Some(Left::Voided(voided)),
        (Some(undone), _) => Some(Left::Undone(undone)),
        (None, Some(voided)) => Some(Left::Voided(voided)),
        (None, None) => {
            let counts = all.counted().is_some_and(|p| p.id == payment.id);
            (!counts).then_some(Left::Double)
        }
    }
}

/// Those of the `sales` of `shift` that were not paid when it closed, by what the server had then
/// (research R12), so it never changes; while the shift is open, those not paid now.
pub async fn not_paid(shift: &Shift, sales: &[Placed]) -> laravel::Result<Vec<Sale>> {
    let had = |ms: i64| shift.closed_arrived_ms.is_none_or(|closed| ms <= closed);
    let later: Vec<&Sale> = sales
        .iter()
        .filter(|p| p.sale.payment == Payment::Later && had(p.sale.arrived_ms))
        .filter(|p| !p.after_closing)
        .map(|p| &p.sale)
        .collect();
    let ids: Vec<Uuid> = later.iter().map(|s| s.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let payments = Payments::of(ids).await?;
    let owed = |sale: &&Sale| {
        let voided = voids.get(&sale.id).and_then(VoidHistory::approved_ms);
        let paid = payments
            .get(&sale.id)
            .and_then(|p| p.counted_at_closing(shift));
        !voided.is_some_and(had) && paid.is_none()
    };
    Ok(later.into_iter().filter(owed).cloned().collect())
}
