use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::str::Uuid;

use crate::models::{Payment, RefSource, Shift, ShiftPolicy, UndoHistory, User};

/// Money taken for a sale that was to be paid later (014 research R10). Never changed or deleted;
/// a mistake is undone. The payment fields follow the rules of `Sale`.
#[model]
pub struct LaterPayment {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    /// The shift that took the money; None for the owner's on the web with none open.
    pub shift_id: Option<Uuid>,
    pub payment: Payment,
    pub payment_version_id: Option<Uuid>,
    pub payment_ref: Option<String>,
    pub ref_source: Option<RefSource>,
    pub ref_read: Option<String>,
    pub photo_sha256: Option<String>,
    pub amount_read_minor: Option<i64>,
    pub amount_minor: i64,
    pub user_id: Uuid,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub phone_id: Option<Uuid>,
    pub submit_key: String,
    /// The payment that this one was made with, for another sale of the same order (024). That one has
    /// the reference and the photo, and is the one undone.
    pub with_id: Option<Uuid>,
}

impl LaterPayment {
    /// The payment that is asked to be undone when this one is: it is taken back with those it was
    /// made with (024 research R9).
    pub fn undone_by(&self) -> Uuid {
        self.with_id.unwrap_or(self.id)
    }

    /// The rows made with any of `firsts`, without those themselves.
    pub async fn with(firsts: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        let firsts = firsts.into_iter().map(Some);
        Self::query()
            .filter(Self::with_id.is_in(firsts))
            .get()
            .await
    }

    /// All that was paid in one go with it.
    pub async fn whole_minor(&self) -> laravel::Result<i64> {
        let first = Self::find_or_fail(self.undone_by()).await?;
        let rest = Self::with([first.id]).await?;
        Ok(first.amount_minor + rest.iter().map(|row| row.amount_minor).sum::<i64>())
    }

    /// The payment that a tablet recorded under `key`.
    pub async fn recorded_on(phone: Uuid, key: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::phone_id.eq(Some(phone)))
            .filter(Self::submit_key.eq(key.to_owned()))
            .first()
            .await
    }

    /// The payment that counts for each of `sales`.
    pub async fn counted(
        sales: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let payments = Payments::of(sales).await?;
        let counted =
            |(sale, payments): (Uuid, Payments)| Some((sale, payments.counted()?.clone()));
        Ok(payments.into_iter().filter_map(counted).collect())
    }
}

/// What was paid for one sale, the first payment made first, each with the history of undoing it.
#[derive(Clone, Debug, Default)]
pub struct Payments(pub Vec<(LaterPayment, UndoHistory)>);

impl Payments {
    /// Those of `sales`, read with three queries; a sale with no later payment has none.
    pub async fn of(sales: impl IntoIterator<Item = Uuid>) -> laravel::Result<HashMap<Uuid, Self>> {
        let payments = LaterPayment::query()
            .filter(LaterPayment::sale_id.is_in(sales))
            .order_by(LaterPayment::ts_ms.asc())
            .order_by(LaterPayment::arrived_ms.asc())
            .order_by(LaterPayment::id.asc())
            .get()
            .await?;
        let undos = UndoHistory::of(payments.iter().map(LaterPayment::undone_by)).await?;
        let mut by_sale: HashMap<Uuid, Self> = HashMap::new();
        for payment in payments {
            let undo = undos.get(&payment.undone_by()).cloned();
            let undo = undo.unwrap_or_default();
            let payments = by_sale.entry(payment.sale_id).or_default();
            payments.0.push((payment, undo));
        }
        Ok(by_sale)
    }

    /// The one that pays the sale: the first one made that was not undone (014 research R11).
    pub fn counted(&self) -> Option<&LaterPayment> {
        let mut standing = self.0.iter().filter(|(_, undo)| undo.undone_ms().is_none());
        standing.next().map(|(payment, _)| payment)
    }

    /// [`Self::counted`] while another payment stands beside it.
    pub fn counted_of_several(&self) -> Option<&LaterPayment> {
        let standing = self.0.iter().filter(|(_, undo)| undo.undone_ms().is_none());
        if standing.count() > 1 {
            self.counted()
        } else {
            None
        }
    }

    /// The one that paid the sale when `shift` closed, by what the server had then (R12); while the
    /// shift is open, the one that pays it now.
    pub fn counted_at_closing(&self, shift: &Shift) -> Option<&LaterPayment> {
        let (Some(closed), Some(arrived)) = (shift.closed_ms, shift.closed_arrived_ms) else {
            return self.counted();
        };
        let mut standing = self.0.iter().filter(|(payment, undo)| {
            let undone = undo.undone_ms().is_some_and(|ms| ms <= arrived);
            payment.ts_ms <= closed && payment.arrived_ms <= arrived && !undone
        });
        standing.next().map(|(payment, _)| payment)
    }

    pub fn undo_of(&self, payment: Uuid) -> Option<&UndoHistory> {
        let found = self.0.iter().find(|(p, _)| p.id == payment);
        found.map(|(_, undo)| undo)
    }
}

/// The owner reaches every payment, an attendant those in their own open shift.
pub struct LaterPaymentPolicy;

#[policy]
impl LaterPaymentPolicy {
    pub async fn view(user: &User, payment: &LaterPayment) -> laravel::Result<Access> {
        if user.is_owner() {
            return Ok(Access::allow());
        }
        let shift = match payment.shift_id {
            Some(id) => Shift::find(id).await?,
            None => None,
        };
        Ok(match shift {
            Some(shift) => ShiftPolicy::reach(user, &shift),
            None => Access::deny_as_not_found(),
        })
    }

    /// An attendant asks only about money they took themself (014 FR-035).
    pub async fn request_undo(user: &User, payment: &LaterPayment) -> laravel::Result<Access> {
        if user.is_owner() || payment.user_id == user.id {
            Self::view(user, payment).await
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}
