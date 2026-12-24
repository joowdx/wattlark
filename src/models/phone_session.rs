//! An attendant signed in on a phone (spec 010, research R1): auth state like `sessions`. The
//! token is stored only as SHA-256 hex; an ended session keeps its first reason and never reopens.

use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{Phone, Shop, User, token_hash};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    SignedOut,
    /// Someone else signed in on the same phone (013 research R6).
    Replaced,
    ShiftClosed,
    Disabled,
    PasswordReset,
    Revoked,
}

impl EndReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::SignedOut => "signed_out",
            Self::Replaced => "replaced",
            Self::ShiftClosed => "shift_closed",
            Self::Disabled => "disabled",
            Self::PasswordReset => "password_reset",
            Self::Revoked => "revoked",
        }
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
    /// The password sign-in this session came from.
    pub sign_in_id: Option<Uuid>,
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

    /// Ends every live session of `user`, on any phone.
    pub async fn end_for_user(user: Uuid, reason: EndReason, now_ms: i64) -> laravel::Result<()> {
        let reason = reason.code();
        db::query!(
            "UPDATE phone_sessions SET ended_ms = {now_ms}, end_reason = {reason}
             WHERE user_id = {user} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Ends every live session on `phone`.
    pub async fn end_on_phone(phone: Uuid, reason: EndReason, now_ms: i64) -> laravel::Result<()> {
        let reason = reason.code();
        db::query!(
            "UPDATE phone_sessions SET ended_ms = {now_ms}, end_reason = {reason}
             WHERE phone_id = {phone} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Marks the session and its phone as just used. A phone whose contact is overdue keeps when it
    /// was last seen until its next contact, which writes down how long it was away.
    pub async fn touch(&self, app_version: Option<i64>, now_ms: i64) -> laravel::Result<()> {
        let (id, phone) = (self.id, self.phone_id);
        db::query!(
            "UPDATE phone_sessions SET last_active_ms = max(last_active_ms, {now_ms})
             WHERE id = {id} AND ended_ms IS NULL"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE phones SET last_seen_ms = CASE WHEN contact_due_ms < {now_ms} THEN last_seen_ms
                    ELSE max(coalesce(last_seen_ms, 0), {now_ms}) END,
                    app_version = coalesce({app_version}, app_version)
             WHERE id = {phone}"
        )
        .update()
        .await?;
        Ok(())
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
