//! Every record a tablet sent after waiting on it (spec 013, research R4): stored, or held for the
//! owner. Never changed or deleted, so nothing that arrived can be lost.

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
    GcashRefUsed,
    UnknownPrice,
    ShiftAlreadyClosed,
    VoidLive,
    WaitsForHeld,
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
    /// The key of the held shift or sale this one belongs to.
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
