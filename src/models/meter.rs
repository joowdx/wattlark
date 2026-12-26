use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{Account, MeterChannel, Shop};

/// Whether the meter takes the password that is stored for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PasswordStatus {
    #[default]
    Ok,
    NeedsPassword,
}

/// A meter of the shop. `driver` names the `MeterDriver` that reads it.
#[model(table = "meters")]
pub struct Meter {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub mac: String,
    pub driver: String,
    pub model: String,
    /// What the owner or the meter's app calls it.
    pub name: Option<String>,
    /// The account it signs in with; one with a password of its own, or an open one, has none.
    pub account_id: Option<Uuid>,
    #[serde(skip)]
    pub password_ct: Option<Vec<u8>>,
    #[serde(skip)]
    pub password_nonce: Option<Vec<u8>>,
    pub password_set_ms: Option<i64>,
    #[default]
    pub password_status: PasswordStatus,
    /// It answers without a password (022 US3).
    #[default]
    pub open: bool,
    pub last_ip: Option<String>,
    #[default]
    pub enabled: bool,
    pub created_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub account: BelongsTo<Option<Account>>,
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
            model: crate::support::fake::FAKE_MODEL,
            created_ms: crate::support::now_ms(),
        })
    }
    /// With its channels 1 to `count`, whose ids [`fake::channel_of`] tells.
    ///
    /// [`fake::channel_of`]: crate::support::fake::channel_of
    pub fn with_channels(self, count: i64) -> Self {
        self.after_creating(move |meter| async move {
            for number in 1..=count {
                create!(MeterChannel {
                    id: crate::support::fake::channel_of(meter.id, number),
                    shop_id: meter.shop_id,
                    meter_id: meter.id,
                    number,
                })
                .await?;
            }
            Ok(())
        })
    }
}
