//! The shop's Android phones (spec 010). `devices` already means metering plugs, so a phone is a
//! `Phone` in code. A phone holds a long-lived device token; an attendant signs in on it for a
//! session token. Both are stored only as SHA-256 hex (research R1).

use laravel::auth::{Access, policy};
use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{Shop, User};
use crate::support::sha256_hex;

/// How long an enrolment code can be redeemed (research R4).
pub const ENROLMENT_CODE_MS: i64 = 600_000;

/// A tablet untouched this long asks for the attendant's PIN (013 US5). Nothing ends on the server.
pub const IDLE_LIMIT_MS: i64 = 900_000;

/// The SHA-256 hex a token or code is stored as.
pub fn token_hash(token: &str) -> String {
    sha256_hex(token.as_bytes())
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
    /// When the next contact is expected (013 research R15); past it the phone is offline.
    pub contact_due_ms: Option<i64>,
    /// Records waiting on the phone at its last contact.
    pub waiting: i64,
    /// The last `X-Wattlark-App` version the phone sent.
    pub app_version: Option<i64>,
    /// The number of the last record it had sent when the data was built again (017); else 0.
    pub records_before: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to(foreign_key = "enrolled_by")]
    pub enroller: BelongsTo<User>,
}

impl Phone {
    pub fn is_revoked(&self) -> bool {
        self.revoked_ms.is_some()
    }

    /// Its next contact is overdue. One never seen, or revoked, is not waited for.
    pub fn is_offline(&self, now_ms: i64) -> bool {
        !self.is_revoked() && self.contact_due_ms.is_some_and(|due| now_ms > due)
    }

    pub fn is_online(&self, now_ms: i64) -> bool {
        !self.is_revoked() && self.contact_due_ms.is_some_and(|due| now_ms <= due)
    }

    /// The phone holding `token`, revoked or not.
    pub async fn by_token(token: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::token_hash.eq(token_hash(token)))
            .first()
            .await
    }

    /// Keeps a contact: what waits on the phone and when the next one is due.
    pub async fn contacted(
        &self,
        waiting: i64,
        app_version: Option<i64>,
        due_ms: i64,
        now_ms: i64,
    ) -> laravel::Result<()> {
        let id = self.id;
        db::query!(
            "UPDATE phones SET last_seen_ms = {now_ms}, contact_due_ms = {due_ms},
                    waiting = {waiting}, app_version = coalesce({app_version}, app_version)
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    /// Those of the phones `ids` that are no longer in use.
    pub async fn revoked(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<std::collections::HashSet<Uuid>> {
        let phones = Self::query().filter(Self::id.is_in(ids)).get().await?;
        let revoked = phones.into_iter().filter(Self::is_revoked);
        Ok(revoked.map(|p| p.id).collect())
    }

    /// The names of the phones `ids`, revoked ones included, in one query.
    pub async fn names(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<std::collections::HashMap<Uuid, String>> {
        let phones = Self::query().filter(Self::id.is_in(ids)).get().await?;
        Ok(phones.into_iter().map(|p| (p.id, p.name)).collect())
    }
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
            waiting: 0,
            records_before: 0,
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
