use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Payment, Sale, SaleState, Shop, User, VoidHistory};

/// A cash-drawer period at one shop. Open until closed; closing is the only change the store
/// allows (003 research R4), and only one shift per shop is open at a time.
#[model]
pub struct Shift {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub opened_by: Uuid,
    pub opened_ms: i64,
    pub opened_arrived_ms: i64,
    pub opened_certain: bool,
    /// The key of the tablet's record that opened it.
    pub opened_key: Option<String>,
    /// The shift that was open when this one, opened offline, arrived.
    pub overlaps_id: Option<Uuid>,
    pub float_minor: i64,
    pub closed_by: Option<Uuid>,
    pub closed_ms: Option<i64>,
    pub closed_arrived_ms: Option<i64>,
    pub closed_certain: Option<bool>,
    pub closed_key: Option<String>,
    pub counted_minor: Option<i64>,
    pub expected_minor: Option<i64>,
    pub gcash_minor: Option<i64>,
    pub opened_phone_id: Option<Uuid>,
    pub closed_phone_id: Option<Uuid>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to(foreign_key = "opened_by")]
    pub opener: BelongsTo<User>,
}

impl Shift {
    pub fn is_open(&self) -> bool {
        self.closed_ms.is_none()
    }

    /// The shop's open shift, if any: the one that overlapped no other when it arrived, else the
    /// one opened first.
    pub async fn open_in(shop: Uuid) -> laravel::Result<Option<Self>> {
        let open = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::closed_ms.is_null())
            .get()
            .await?;
        Ok(open
            .into_iter()
            .min_by_key(|s| (s.overlaps_id.is_some(), s.opened_ms, s.id)))
    }

    /// The username of who opened it.
    pub async fn attendant(&self) -> laravel::Result<String> {
        let mut names = User::names([self.opened_by]).await?;
        Ok(names.remove(&self.opened_by).unwrap_or_default())
    }
}

/// What a shift took (003 data-model.md "Derived states and totals"). Voided sales count in
/// `voided_minor` only; a pending void still counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShiftTotals {
    pub cash_minor: i64,
    /// The part of `cash_minor` the owner recorded (011 AS1-2).
    pub owner_cash_minor: i64,
    pub gcash_minor: i64,
    pub voided_minor: i64,
    pub pending_count: i64,
    /// While open: float plus cash. Once closed: the amount stored at the close.
    pub expected_minor: i64,
    /// Once closed: cash sales whose void was approved after the close (AS3-7).
    pub adjustment_minor: Option<i64>,
    pub difference_minor: Option<i64>,
}

impl Shift {
    /// The totals of each of `shifts`, from one read of their sales and their voids.
    pub async fn totals(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, ShiftTotals>> {
        let sales = Sale::query()
            .filter(Sale::shift_id.is_in(shifts.iter().map(|s| s.id)))
            .get()
            .await?;
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let voids = VoidHistory::of(&ids).await?;
        let owners = User::owner_ids().await?;
        let none = VoidHistory::default();
        let mut totals: HashMap<Uuid, ShiftTotals> = HashMap::new();
        for sale in &sales {
            let Some(shift) = shifts.iter().find(|s| Some(s.id) == sale.shift_id) else {
                continue;
            };
            let t = totals.entry(shift.id).or_default();
            let history = voids.get(&sale.id).unwrap_or(&none);
            match history.state() {
                SaleState::Voided => {
                    t.voided_minor += sale.total_minor;
                    let after_close = shift
                        .closed_ms
                        .zip(history.approved_ms())
                        .is_some_and(|(closed, approved)| approved > closed);
                    if after_close && sale.payment == Payment::Cash {
                        *t.adjustment_minor.get_or_insert(0) += sale.total_minor;
                    }
                }
                state => {
                    t.pending_count += i64::from(state == SaleState::VoidPending);
                    match sale.payment {
                        Payment::Cash => {
                            t.cash_minor += sale.total_minor;
                            if owners.contains(&sale.recorded_by) {
                                t.owner_cash_minor += sale.total_minor;
                            }
                        }
                        Payment::Gcash => t.gcash_minor += sale.total_minor,
                    }
                }
            }
        }
        for shift in shifts {
            let t = totals.entry(shift.id).or_default();
            t.expected_minor = shift
                .expected_minor
                .unwrap_or(shift.float_minor + t.cash_minor);
            t.difference_minor = shift.counted_minor.map(|c| c - t.expected_minor);
        }
        Ok(totals)
    }
}

#[factory(Shift)]
pub struct ShiftFactory;

impl ShiftFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Shift> {
        let now = crate::support::now_ms();
        create!(Shift {
            shop: Shop::factory(),
            opener: User::factory(),
            opened_ms: now,
            opened_arrived_ms: now,
            opened_certain: true,
            float_minor: 0,
        })
    }

    /// A shift `by` closed now with nothing taken and nothing counted.
    pub fn closed(self, by: Uuid) -> Self {
        let now = crate::support::now_ms();
        self.state(move |shift, _| {
            shift
                .closed_by(Some(by))
                .closed_ms(Some(now))
                .closed_arrived_ms(Some(now))
                .closed_certain(Some(true))
                .counted_minor(Some(0))
                .expected_minor(Some(0))
                .gcash_minor(Some(0))
        })
    }
}

/// The owner may act on any shift; an attendant only on their own open shift of their shop.
/// Anything else is not found to an attendant, never forbidden (003 research R12).
pub struct ShiftPolicy;

#[policy]
impl ShiftPolicy {
    pub fn view(user: &User, shift: &Shift) -> Access {
        Self::reach(user, shift)
    }

    pub fn record_sale(user: &User, shift: &Shift) -> Access {
        Self::reach(user, shift)
    }

    pub fn close(user: &User, shift: &Shift) -> Access {
        Self::reach(user, shift)
    }
}

impl ShiftPolicy {
    pub fn reach(user: &User, shift: &Shift) -> Access {
        let own_open = user.is_attendant()
            && user.shop_id == Some(shift.shop_id)
            && shift.opened_by == user.id
            && shift.is_open();
        if user.is_owner() || own_open {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
