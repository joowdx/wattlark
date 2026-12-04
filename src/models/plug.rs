use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Account, Shop};

/// A metering plug (`devices` in the store). `driver` names the `PlugDriver` that reads it.
#[model(table = "devices")]
pub struct Plug {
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

#[factory(Plug)]
pub struct PlugFactory;

impl PlugFactory {
    /// The account must share the plug's shop: create with `.recycle(&shop)`.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Plug> {
        let n: u32 = fake.unique().number(1..0xFF_FFFF);
        create!(Plug {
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
