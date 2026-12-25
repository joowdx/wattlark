use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Account, Shop};

/// A meter of the shop. `driver` names the `PlugDriver` that reads it.
#[model(table = "meters")]
pub struct Meter {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub mac: String,
    pub driver: String,
    pub account_id: Uuid,
    pub model: Option<String>,
    pub last_ip: Option<String>,
    #[default]
    pub enabled: bool,
    pub created_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub account: BelongsTo<Account>,
}

#[factory(Meter)]
pub struct MeterFactory;

impl MeterFactory {
    /// The account must share the meter's shop: create with `.recycle(&shop)`.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Meter> {
        let n: u32 = fake.unique().number(1..0xFF_FFFF);
        create!(Meter {
            shop: Shop::factory(),
            account: Account::factory(),
            mac: format!(
                "A8:42:A1:{:02X}:{:02X}:{:02X}",
                n >> 16,
                (n >> 8) & 0xFF,
                n & 0xFF
            ),
            driver: crate::support::fake::FAKE_DRIVER,
            model: Some(crate::support::fake::FAKE_MODEL.to_owned()),
            created_ms: crate::support::now_ms(),
        })
    }
}
