//! Every record a tablet sent after waiting on it (spec 013, research R4): stored, or held for the
//! owner. Never changed or deleted, so nothing that arrived can be lost.

use std::collections::HashMap;

use laravel::db;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{Phone, PhoneSignIn, Shop, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    ShiftOpen,
    ShiftClose,
    Sale,
    VoidRequest,
    Stock,
    Queue,
    Payment,
    PaymentUndo,
    /// A photo of an order that was added, replaced or removed (spec 021).
    Photos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RecordOutcome {
    Stored,
    Held,
}

/// Why a record waits for the owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HeldReason {
    MadeAfterRevoke,
    MadeAfterDisable,
    UnknownSignIn,
    ReferenceUsed,
    UnknownPrice,
    /// Its package never had these parts before the sale.
    UnknownParts,
    ShiftAlreadyClosed,
    VoidLive,
    WaitsForHeld,
    /// Clothes of an order that nobody paid were released.
    NotPaid,
    Unreadable,
    CannotStore,
}

#[model]
pub struct PhoneRecord {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub phone_id: Uuid,
    /// The tablet's key for it, the same however often it is sent.
    pub record_key: String,
    /// The tablet's number for it, in the order made; a missing number is a lost record.
    pub seq: i64,
    pub kind: Option<RecordKind>,
    pub user_id: Option<Uuid>,
    pub sign_in_id: Option<Uuid>,
    pub made_ms: i64,
    pub time_certain: bool,
    pub arrived_ms: i64,
    /// What the tablet sent, as JSON.
    pub payload: String,
    pub outcome: RecordOutcome,
    pub held_reason: Option<HeldReason>,
    /// The key of the held record this one belongs to.
    pub waits_for_key: Option<String>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub phone: BelongsTo<Phone>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub sign_in: BelongsTo<Option<PhoneSignIn>>,
}

/// Numbers of a tablet in a row that never arrived, with when the records around them were made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MissingRecords {
    pub first: i64,
    pub last: i64,
    /// None when they come before the first one that arrived, or that arrived since a rebuild.
    pub after_ms: Option<i64>,
    pub before_ms: i64,
}

#[derive(db::FromRow)]
struct Gap {
    phone_id: Uuid,
    before_seq: i64,
    after_ms: Option<i64>,
    seq: i64,
    made_ms: i64,
}

#[derive(db::FromRow)]
struct Uncertain {
    phone_id: Uuid,
    records: i64,
}

impl PhoneRecord {
    /// How many records of each tablet of `shop` have a time that is not certain.
    pub async fn uncertain(shop: Uuid) -> laravel::Result<HashMap<Uuid, i64>> {
        let rows = db::query!(
            "SELECT phone_id, count(*) AS records FROM phone_records
             WHERE shop_id = {shop} AND NOT time_certain GROUP BY phone_id"
        )
        .select_as::<Uncertain>()
        .await?;
        Ok(rows.into_iter().map(|r| (r.phone_id, r.records)).collect())
    }

    /// Every gap in the numbers of each tablet of `shop`, after those it had sent before a rebuild.
    /// Worked out when read, so one that is filled later is gone by itself.
    pub async fn missing(shop: Uuid) -> laravel::Result<HashMap<Uuid, Vec<MissingRecords>>> {
        let gaps = db::query!(
            "SELECT phone_id, before_seq, after_ms, seq, made_ms FROM (
                 SELECT phone_id, seq, made_ms,
                        lag(seq, 1, records_before) OVER numbered AS before_seq,
                        lag(made_ms) OVER numbered AS after_ms
                 FROM phone_records JOIN phones ON phones.id = phone_id
                 WHERE phone_records.shop_id = {shop} AND seq > records_before
                 WINDOW numbered AS (PARTITION BY phone_id ORDER BY seq)
             ) AS neighbours
             WHERE seq > before_seq + 1 ORDER BY phone_id, seq"
        )
        .select_as::<Gap>()
        .await?;
        let mut missing: HashMap<Uuid, Vec<MissingRecords>> = HashMap::new();
        for gap in gaps {
            missing
                .entry(gap.phone_id)
                .or_default()
                .push(MissingRecords {
                    first: gap.before_seq + 1,
                    last: gap.seq - 1,
                    after_ms: gap.after_ms,
                    before_ms: gap.made_ms,
                });
        }
        Ok(missing)
    }
}

#[factory(PhoneRecord)]
pub struct PhoneRecordFactory;

impl PhoneRecordFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<PhoneRecord> {
        let now = crate::support::now_ms();
        create!(PhoneRecord {
            shop: Shop::factory(),
            phone: Phone::factory(),
            user: User::factory(),
            sign_in: PhoneSignIn::factory(),
            record_key: laravel::str::random(32),
            seq: 1,
            kind: Some(RecordKind::Sale),
            made_ms: now,
            time_certain: true,
            arrived_ms: now,
            payload: "{}".to_owned(),
            outcome: RecordOutcome::Stored,
        })
    }

    pub fn held(self, reason: HeldReason) -> Self {
        self.state(move |record, _| {
            record
                .outcome(RecordOutcome::Held)
                .held_reason(Some(reason))
        })
    }
}
