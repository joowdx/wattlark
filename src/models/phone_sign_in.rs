//! An attendant's proven password on one tablet (spec 013, research R5): every record the tablet
//! sends names one. The key it opens a session with is stored only as SHA-256 hex.

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{Phone, Shop, User, token_hash};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SignInEnd {
    /// The attendant typed their password online again.
    Renewed,
    PasswordReset,
    Disabled,
    Revoked,
}

/// One live row per tablet and attendant. Ends once, never reopens.
#[model]
pub struct PhoneSignIn {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub phone_id: Uuid,
    pub user_id: Uuid,
    #[serde(skip)]
    pub key_hash: String,
    pub from_ms: i64,
    pub ended_ms: Option<i64>,
    pub end_reason: Option<SignInEnd>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub phone: BelongsTo<Phone>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(PhoneSignIn)]
pub struct PhoneSignInFactory;

impl PhoneSignInFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PhoneSignIn> {
        create!(PhoneSignIn {
            shop: Shop::factory(),
            phone: Phone::factory(),
            user: User::factory(),
            key_hash: token_hash(&laravel::str::random(48)),
            from_ms: crate::support::now_ms(),
        })
    }

    /// The sign-in answers to `key`.
    pub fn key(self, key: &str) -> Self {
        let hash = token_hash(key);
        self.state(move |sign_in, _| sign_in.key_hash(hash.clone()))
    }
}
