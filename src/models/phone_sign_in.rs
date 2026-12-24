//! An attendant's proven password on one tablet (spec 013, research R5): every record the tablet
//! sends names one. The key it opens a session with is stored only as SHA-256 hex.

use laravel::db;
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

impl SignInEnd {
    fn code(self) -> &'static str {
        match self {
            Self::Renewed => "renewed",
            Self::PasswordReset => "password_reset",
            Self::Disabled => "disabled",
            Self::Revoked => "revoked",
        }
    }

    /// What the app is told; a renewed sign-in was the attendant's own doing.
    pub fn told(self) -> &'static str {
        match self {
            Self::Renewed => "signed_out",
            other => other.code(),
        }
    }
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

impl PhoneSignIn {
    /// Ends the live sign-in of `user` on `phone`, if there is one.
    pub async fn end_on(
        phone: Uuid,
        user: Uuid,
        reason: SignInEnd,
        now_ms: i64,
    ) -> laravel::Result<()> {
        let reason = reason.code();
        db::query!(
            "UPDATE phone_sign_ins SET ended_ms = {now_ms}, end_reason = {reason}
             WHERE phone_id = {phone} AND user_id = {user} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Ends every live sign-in of `user`, on any phone.
    pub async fn end_for_user(user: Uuid, reason: SignInEnd, now_ms: i64) -> laravel::Result<()> {
        let reason = reason.code();
        db::query!(
            "UPDATE phone_sign_ins SET ended_ms = {now_ms}, end_reason = {reason}
             WHERE user_id = {user} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Ends every live sign-in on `phone`.
    pub async fn end_on_phone(phone: Uuid, reason: SignInEnd, now_ms: i64) -> laravel::Result<()> {
        let reason = reason.code();
        db::query!(
            "UPDATE phone_sign_ins SET ended_ms = {now_ms}, end_reason = {reason}
             WHERE phone_id = {phone} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }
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
