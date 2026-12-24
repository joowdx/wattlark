use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{HeldReason, PhoneRecord, RecordOutcome, Shop, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HeldOutcome {
    Accept,
    Refuse,
}

/// The owner's one answer to a held record (spec 013, research R4).
#[model]
pub struct HeldDecision {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub record_id: Uuid,
    pub outcome: HeldOutcome,
    pub reason: String,
    pub decided_by: Uuid,
    pub ts_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub record: BelongsTo<PhoneRecord>,
    #[belongs_to(foreign_key = "decided_by")]
    pub decider: BelongsTo<User>,
}

impl HeldDecision {
    /// Whether the owner refused the held record.
    pub async fn refused(record: Uuid) -> laravel::Result<bool> {
        HeldDecision::query()
            .filter(HeldDecision::record_id.eq(record))
            .filter(HeldDecision::outcome.eq(HeldOutcome::Refuse))
            .exists()
            .await
    }
}

#[factory(HeldDecision)]
pub struct HeldDecisionFactory;

impl HeldDecisionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<HeldDecision> {
        create!(HeldDecision {
            shop: Shop::factory(),
            record: PhoneRecord::factory().held(HeldReason::ReferenceUsed),
            outcome: HeldOutcome::Accept,
            reason: "Checked with the attendant".to_owned(),
            decider: User::factory(),
            ts_ms: crate::support::now_ms(),
        })
    }
}

/// Only the owner decides, and only what was held.
pub struct HeldRecordPolicy;

#[policy]
impl HeldRecordPolicy {
    pub fn decide(user: &User, record: &PhoneRecord) -> Access {
        if user.is_owner() && record.outcome == RecordOutcome::Held {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
