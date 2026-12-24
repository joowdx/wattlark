use laravel::str::Uuid;
use serde::Serialize;

use super::{MethodTotalResource, MoneyResource};
use crate::models::{NoShiftDay, User};
use crate::services::method_totals::MethodTotals;
use crate::support::Money;

/// One row of Shifts for an owner's sales of a day with no shift open (011 contracts/ui-props.md).
#[derive(Debug, Serialize)]
pub struct NoShiftRow {
    pub date: String,
    pub owner_id: Uuid,
    pub owner: String,
    pub sales: i64,
    pub cash: MoneyResource,
    pub methods: Vec<MethodTotalResource>,
    #[serde(skip)]
    pub took: MethodTotals,
    pub voided: MoneyResource,
    pub last_ms: i64,
}

impl NoShiftRow {
    pub async fn many(days: Vec<NoShiftDay>, currency: &str) -> laravel::Result<Vec<Self>> {
        let owners: Vec<Uuid> = days.iter().map(|d| d.owner).collect();
        let names = User::names(owners).await?;
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        Ok(days
            .into_iter()
            .map(|d| Self {
                owner: names.get(&d.owner).cloned().unwrap_or_default(),
                owner_id: d.owner,
                date: d.date,
                sales: d.sales,
                cash: money(d.cash_minor),
                methods: MethodTotalResource::many(&d.methods, currency),
                took: d.methods,
                voided: money(d.voided_minor),
                last_ms: d.last_ms,
            })
            .collect())
    }
}
