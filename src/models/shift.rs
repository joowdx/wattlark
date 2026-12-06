use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Shop, User};

/// A cash-drawer period at one shop. Open until closed; closing is the only change the store
/// allows (003 research R4), and only one shift per shop is open at a time.
#[model]
pub struct Shift {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub opened_by: Uuid,
    pub opened_ms: i64,
    pub float_minor: i64,
    pub closed_by: Option<Uuid>,
    pub closed_ms: Option<i64>,
    pub counted_minor: Option<i64>,
    pub expected_minor: Option<i64>,
    pub gcash_minor: Option<i64>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to(foreign_key = "opened_by")]
    pub opener: BelongsTo<User>,
}

impl Shift {
    pub fn is_open(&self) -> bool {
        self.closed_ms.is_none()
    }

    /// The shop's open shift, if any.
    pub async fn open_in(shop: Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::closed_ms.is_null())
            .first()
            .await
    }
}

#[factory(Shift)]
pub struct ShiftFactory;

impl ShiftFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Shift> {
        create!(Shift {
            shop: Shop::factory(),
            opener: User::factory(),
            opened_ms: crate::support::now_ms(),
            float_minor: 0,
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
