use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Phone, Shop};

/// A time a tablet was without contact, from its last contact to the next (spec 013, research R15).
#[model]
pub struct PhoneStretch {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub phone_id: Uuid,
    pub from_ms: i64,
    pub to_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub phone: BelongsTo<Phone>,
}

#[factory(PhoneStretch)]
pub struct PhoneStretchFactory;

impl PhoneStretchFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PhoneStretch> {
        let now = crate::support::now_ms();
        create!(PhoneStretch {
            shop: Shop::factory(),
            phone: Phone::factory(),
            from_ms: now - 600_000,
            to_ms: now,
        })
    }
}
