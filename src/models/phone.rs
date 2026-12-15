//! The shop's Android phones (spec 010). `devices` already means metering plugs, so a phone is a
//! `Phone` in code. A phone holds a long-lived device token; an attendant signs in on it for a
//! session token. Both are stored only as SHA-256 hex (research R1).

use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::{Shop, User};

/// How long an enrolment code can be redeemed (research R4).
pub const ENROLMENT_CODE_MS: i64 = 600_000;

/// A session untouched this long ends as `idle` (FR-004).
pub const IDLE_LIMIT_MS: i64 = 900_000;

/// The SHA-256 hex a token or code is stored as.
pub fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[model]
pub struct Phone {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub enrolled_by: Uuid,
    pub enrolled_ms: i64,
    pub revoked_by: Option<Uuid>,
    pub revoked_ms: Option<i64>,
    pub last_seen_ms: Option<i64>,
    /// The last `X-Wattlark-App` version the phone sent.
    pub app_version: Option<i64>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to(foreign_key = "enrolled_by")]
    pub enroller: BelongsTo<User>,
}

impl Phone {
    pub fn is_revoked(&self) -> bool {
        self.revoked_ms.is_some()
    }

    /// The phone holding `token`, revoked or not.
    pub async fn by_token(token: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::token_hash.eq(token_hash(token)))
            .first()
            .await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    SignedOut,
    Idle,
    ShiftClosed,
    Disabled,
    PasswordReset,
    Revoked,
}

/// A one-time code the owner shows to enrol a phone; expires after ten minutes.
#[model]
pub struct EnrolmentCode {
    pub id: Uuid,
    pub shop_id: Uuid,
    #[serde(skip)]
    pub code_hash: String,
    pub phone_name: String,
    pub created_by: Uuid,
    pub created_ms: i64,
    pub expires_ms: i64,
    pub used_ms: Option<i64>,
    pub used_phone_id: Option<Uuid>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

impl EnrolmentCode {
    pub fn redeemable(&self, now_ms: i64) -> bool {
        self.used_ms.is_none() && now_ms < self.expires_ms
    }
}

/// An attendant signed in on a phone. Auth state, like `sessions`: `last_active_ms` moves freely
/// and an ended session never reopens.
#[model]
pub struct PhoneSession {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub phone_id: Uuid,
    pub user_id: Uuid,
    #[serde(skip)]
    pub token_hash: String,
    pub started_ms: i64,
    pub last_active_ms: i64,
    pub ended_ms: Option<i64>,
    pub end_reason: Option<EndReason>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub phone: BelongsTo<Phone>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl EndReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::SignedOut => "signed_out",
            Self::Idle => "idle",
            Self::ShiftClosed => "shift_closed",
            Self::Disabled => "disabled",
            Self::PasswordReset => "password_reset",
            Self::Revoked => "revoked",
        }
    }
}

impl PhoneSession {
    pub fn is_live(&self) -> bool {
        self.ended_ms.is_none()
    }

    /// The session holding `token`, ended or not.
    pub async fn by_token(token: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::token_hash.eq(token_hash(token)))
            .first()
            .await
    }

    /// Ends the session if still live; a session already ended keeps its first reason.
    pub async fn end(id: Uuid, reason: EndReason, now_ms: i64) -> laravel::Result<()> {
        let reason = reason.code();
        db::query!(
            "UPDATE phone_sessions SET ended_ms = {now_ms}, end_reason = {reason}
             WHERE id = {id} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Marks the session and its phone as just used.
    pub async fn touch(&self, app_version: Option<i64>, now_ms: i64) -> laravel::Result<()> {
        let (id, phone) = (self.id, self.phone_id);
        db::query!(
            "UPDATE phone_sessions SET last_active_ms = max(last_active_ms, {now_ms})
             WHERE id = {id} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE phones SET last_seen_ms = max(coalesce(last_seen_ms, 0), {now_ms}),
                    app_version = coalesce({app_version}, app_version)
             WHERE id = {phone}"
        )
        .update()
        .await?;
        Ok(())
    }
}

#[factory(Phone)]
pub struct PhoneFactory;

impl PhoneFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Phone> {
        create!(Phone {
            shop: Shop::factory(),
            name: format!("Phone {}", fake.unique().number(1..1_000_000)),
            token_hash: token_hash(&laravel::str::random(40)),
            enroller: User::factory(),
            enrolled_ms: crate::support::now_ms(),
        })
    }

    /// The phone answers to `token`.
    pub fn token(self, token: &str) -> Self {
        let hash = token_hash(token);
        self.state(move |phone, _| phone.token_hash(hash.clone()))
    }
}

#[factory(EnrolmentCode)]
pub struct EnrolmentCodeFactory;

impl EnrolmentCodeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<EnrolmentCode> {
        let now = crate::support::now_ms();
        create!(EnrolmentCode {
            shop: Shop::factory(),
            code_hash: token_hash(&laravel::str::random(8)),
            phone_name: format!("Phone {}", fake.unique().number(1..1_000_000)),
            creator: User::factory(),
            created_ms: now,
            expires_ms: now + ENROLMENT_CODE_MS,
        })
    }
}

#[factory(PhoneSession)]
pub struct PhoneSessionFactory;

impl PhoneSessionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PhoneSession> {
        let now = crate::support::now_ms();
        create!(PhoneSession {
            shop: Shop::factory(),
            phone: Phone::factory(),
            user: User::factory(),
            token_hash: token_hash(&laravel::str::random(40)),
            started_ms: now,
            last_active_ms: now,
        })
    }

    /// The session answers to `token`.
    pub fn token(self, token: &str) -> Self {
        let hash = token_hash(token);
        self.state(move |session, _| session.token_hash(hash.clone()))
    }
}

/// Only the owner enrols, names or revokes phones; attendants never see them.
pub struct PhonePolicy;

#[policy]
impl PhonePolicy {
    pub fn manage(user: &User) -> bool {
        user.is_owner()
    }

    pub fn revoke(user: &User, _phone: &Phone) -> Access {
        if user.is_owner() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
