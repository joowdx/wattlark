use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::Shop;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Vendor {
    Tplink,
}

impl Vendor {
    /// The name drivers and scanners use for this vendor.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tplink => "tplink",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    Ok,
    NeedsPassword,
}

/// A vendor cloud login. The password is sealed by `SecretBox` and never serialized.
#[model(table = "vendor_accounts")]
pub struct Account {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub vendor: Vendor,
    pub username: String,
    #[serde(skip)]
    pub password_ct: Vec<u8>,
    #[serde(skip)]
    pub password_nonce: Vec<u8>,
    pub password_set_ms: i64,
    #[default]
    pub status: AccountStatus,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

#[factory(Account)]
pub struct AccountFactory;

impl AccountFactory {
    /// The sealed bytes are placeholders; tests that open the password seal a real one.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Account> {
        create!(Account {
            shop: Shop::factory(),
            vendor: Vendor::Tplink,
            username: fake.unique().email(),
            password_ct: vec![0u8; 32],
            password_nonce: vec![0u8; 24],
            password_set_ms: crate::support::now_ms(),
        })
    }
}
