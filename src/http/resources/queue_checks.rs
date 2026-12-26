//! The queue page's `To check` (014 contracts/owner-web.md).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::orders::FOUND_MS;
use crate::models::{Machine, MachineKind, Shop, User};
use crate::services::queue_checks::{self, What};
use crate::support::Money;

#[derive(Debug, Serialize)]
pub struct CheckRow {
    pub order_id: Uuid,
    pub number: i64,
    #[serde(flatten)]
    pub what: CheckedStep,
}

/// `by` and `at_ms` are of the step or the payment that counts.
#[derive(Debug, Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum CheckedStep {
    PutInTwice {
        kind: MachineKind,
        /// Which of the order's washes or dries; None when it has one.
        no: Option<i64>,
        machine: String,
        by: String,
        at_ms: i64,
    },
    ReleasedTwice {
        by: String,
        at_ms: i64,
    },
    LateStep,
    PaidTwice {
        amount: MoneyResource,
        by: String,
        at_ms: i64,
    },
    AddedAfterRelease,
    AddedAfterVoid,
    AddedTwice {
        item: String,
        /// The single item, by its number where the order has more than one.
        with: String,
    },
}

impl CheckRow {
    pub async fn many(shop: &Shop, now_ms: i64) -> laravel::Result<Vec<Self>> {
        let found = queue_checks::of(shop.id, now_ms - FOUND_MS).await?;
        if found.is_empty() {
            return Ok(Vec::new());
        }
        let people = User::names(found.iter().filter_map(|c| match &c.what {
            What::PutInTwice { counts: step, .. } | What::ReleasedTwice(step) => Some(step.user_id),
            What::PaidTwice { payment, .. } => Some(payment.user_id),
            What::LateStep
            | What::AddedAfterRelease
            | What::AddedAfterVoid
            | What::AddedTwice { .. } => None,
        }));
        let people = people.await?;
        let machines = Machine::query().filter(Machine::shop_id.eq(shop.id));
        let machines = machines.get().await?.into_iter();
        let machines: HashMap<Uuid, String> = machines.map(|m| (m.id, m.name)).collect();
        let named = |names: &HashMap<Uuid, String>, id: Uuid| names.get(&id).cloned();
        let by = |id: Uuid| named(&people, id).unwrap_or_default();
        let rows = found.into_iter().map(|check| Self {
            order_id: check.order.id,
            number: check.order.number,
            what: match check.what {
                What::PutInTwice {
                    run,
                    numbered,
                    counts,
                } => CheckedStep::PutInTwice {
                    kind: run.kind,
                    no: numbered.then_some(run.no),
                    machine: counts
                        .machine_id
                        .and_then(|id| named(&machines, id))
                        .unwrap_or_default(),
                    by: by(counts.user_id),
                    at_ms: counts.ts_ms,
                },
                What::ReleasedTwice(release) => CheckedStep::ReleasedTwice {
                    by: by(release.user_id),
                    at_ms: release.ts_ms,
                },
                What::LateStep => CheckedStep::LateStep,
                What::PaidTwice {
                    payment,
                    amount_minor,
                } => CheckedStep::PaidTwice {
                    amount: MoneyResource::new(Money(amount_minor), &shop.currency),
                    by: by(payment.user_id),
                    at_ms: payment.ts_ms,
                },
                What::AddedAfterRelease => CheckedStep::AddedAfterRelease,
                What::AddedAfterVoid => CheckedStep::AddedAfterVoid,
                What::AddedTwice { item, with } => CheckedStep::AddedTwice { item, with },
            },
        });
        Ok(rows.collect())
    }
}
