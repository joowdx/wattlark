use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Shop, User};
use crate::services::method_totals::MethodTotals;
use crate::services::shift_totals;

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

    /// The time it closed, or the end of time.
    pub fn end_ms(&self) -> i64 {
        self.closed_ms.unwrap_or(i64::MAX)
    }

    /// The shop's open shifts, the one its sales go into first: the one that overlapped no other
    /// when it arrived, else the one opened first. More than one is open only when a tablet opened
    /// one without the server (013 research R13).
    pub async fn all_open(shop: Uuid) -> laravel::Result<Vec<Self>> {
        let mut open = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::closed_ms.is_null())
            .get()
            .await?;
        open.sort_by_key(|s| (s.overlaps_id.is_some(), s.opened_ms, s.id));
        Ok(open)
    }

    pub async fn open_in(shop: Uuid) -> laravel::Result<Option<Self>> {
        Ok(Self::all_open(shop).await?.into_iter().next())
    }

    /// `user`'s own open shift, the one opened on this phone first.
    pub async fn open_of(user: &User, phone: Uuid) -> laravel::Result<Option<Self>> {
        let Some(shop) = user.shop_id else {
            return Ok(None);
        };
        let open = Self::all_open(shop).await?.into_iter();
        let own = open.filter(|s| s.opened_by == user.id);
        Ok(own.min_by_key(|s| s.opened_phone_id != Some(phone)))
    }

    /// The username of who opened it.
    pub async fn attendant(&self) -> laravel::Result<String> {
        let mut names = User::names([self.opened_by]).await?;
        Ok(names.remove(&self.opened_by).unwrap_or_default())
    }
}

/// What a shift took (003 data-model.md "Derived states and totals"): the money, also for sales of
/// another shift (014 FR-033). Voided sales count in `voided_minor` only; a pending void still counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShiftTotals {
    pub cash_minor: i64,
    /// The part of `cash_minor` the owner recorded (011 AS1-2).
    pub owner_cash_minor: i64,
    pub methods: MethodTotals,
    pub voided_minor: i64,
    pub pending_count: i64,
    /// Sales made and money taken after it closed; in no other figure here but the voids.
    pub after_closing: AfterClosing,
    /// While open: float plus cash. Once closed: the amount stored at the close.
    pub expected_minor: i64,
    pub difference_minor: Option<i64>,
    pub(crate) changes: Adjustment,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AfterClosing {
    pub count: i64,
    pub cash_minor: i64,
    pub methods: MethodTotals,
}

/// What changed a closed shift's expected cash after its closing arrived (013 research R12): cash that
/// came later, voids approved later (003 AS3-7), payments undone later (014 FR-035), and money that
/// turned out to belong to it or to another shift.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Adjustment {
    pub late_count: i64,
    pub late_minor: i64,
    pub voided_count: i64,
    pub voided_minor: i64,
    /// Later payments taken back.
    pub undone_count: i64,
    pub undone_minor: i64,
    pub moved_minor: i64,
    pub expected_now_minor: i64,
}

impl ShiftTotals {
    /// None when nothing changed since the closing.
    pub fn adjustment(&self) -> Option<Adjustment> {
        let c = self.changes;
        let changed = c.late_count + c.voided_count + c.undone_count > 0 || c.moved_minor != 0;
        changed.then_some(c)
    }
}

impl Shift {
    pub async fn totals(shifts: &[Shift]) -> laravel::Result<HashMap<Uuid, ShiftTotals>> {
        shift_totals::of(shifts).await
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
        self.state(move |shift, _| {
            // Read after the opening's, which a clock that moves would otherwise pass.
            let now = crate::support::now_ms();
            shift
                .closed_by(Some(by))
                .closed_ms(Some(now))
                .closed_arrived_ms(Some(now))
                .closed_certain(Some(true))
                .counted_minor(Some(0))
                .expected_minor(Some(0))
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
