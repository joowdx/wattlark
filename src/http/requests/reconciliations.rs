//! The owner's days filter for the reconciliation (004 US3): a range of the shop's days and one
//! person, kept as typed so the form shows what the address says.

use laravel::str::Uuid;

use super::days::{Refused, local_days};
use crate::actions::reconciliations::Period;
use crate::models::{Shop, User};
use crate::support::shop_time;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ReconciliationFilter {
    pub attendant: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl ReconciliationFilter {
    /// With no query at all, the shop's today; one blank end stays open.
    pub fn or_today(self, now_ms: i64, zone: &str) -> laravel::Result<Self> {
        if self.attendant.is_some() || self.from.is_some() || self.to.is_some() {
            return Ok(self);
        }
        let today = shop_time::local_text(now_ms, zone)?[..10].to_owned();
        Ok(Self {
            attendant: None,
            from: Some(today.clone()),
            to: Some(today),
        })
    }

    /// The days and the person, or each refused field's reason.
    pub async fn period(
        &self,
        shop: &Shop,
        people: &[User],
    ) -> laravel::Result<Result<Period, Refused>> {
        let text = |v: &Option<String>| v.as_deref().unwrap_or("").to_owned();
        let days = local_days(&text(&self.from), &text(&self.to)).await?;
        Ok(match (days, self.attendant(people)) {
            (Ok((from, to)), Some(attendant)) => {
                let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
                Ok(Period::Days {
                    from_ms,
                    to_ms,
                    attendant,
                })
            }
            (days, attendant) => {
                let mut refused = days.err().unwrap_or_default();
                if attendant.is_none() {
                    refused.insert(
                        "attendant".to_owned(),
                        "Choose someone who works in this shop.".to_owned(),
                    );
                }
                Err(refused)
            }
        })
    }

    /// `Some(None)` when left blank, `Some(id)` for someone of the shop, `None` otherwise.
    fn attendant(&self, people: &[User]) -> Option<Option<Uuid>> {
        let Some(typed) = self
            .attendant
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        else {
            return Some(None);
        };
        let id: Uuid = typed.parse().ok()?;
        people.iter().any(|u| u.id == id).then_some(Some(id))
    }
}

/// One machine's page keeps the period it was opened from: a shift, or a range of days.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct MachinePeriodQuery {
    pub shift: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl MachinePeriodQuery {
    /// The days part, as the shop's days filter reads it.
    pub fn days(&self) -> ReconciliationFilter {
        ReconciliationFilter {
            attendant: None,
            from: self.from.clone(),
            to: self.to.clone(),
        }
    }
}
