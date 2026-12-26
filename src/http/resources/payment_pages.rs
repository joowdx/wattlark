//! What the page Payments shows beside the payments (026 contracts/owner-web.md "Props").

use laravel::str::Uuid;
use serde::Serialize;

use super::payment_methods::MethodTotalResource;
use super::{MethodRef, MoneyResource};
use crate::models::{Shift, ShiftMethodTotal, User};
use crate::services::payment_list::{MethodNames, Of, PaidBy, PaymentList, Show};
use crate::services::sales_periods::Within;
use crate::support::Money;

#[derive(Debug, Serialize)]
pub struct PaymentTotalsResource {
    pub cash: MoneyResource,
    pub methods: Vec<MethodTotalResource>,
    pub count: u64,
    pub open: OpenPayments,
    pub look: u64,
}

/// Those not ticked as received.
#[derive(Debug, Serialize)]
pub struct OpenPayments {
    pub count: u64,
    pub total: MoneyResource,
}

impl PaymentTotalsResource {
    pub async fn of(
        list: &PaymentList,
        names: &MethodNames,
        currency: &str,
    ) -> laravel::Result<Self> {
        let totals = list.totals().await?;
        let money = |minor: i64| MoneyResource::new(Money(minor), currency);
        let method = |(id, minor): (Uuid, i64)| MethodTotalResource {
            id,
            name: names.of(id).to_owned(),
            total: money(minor),
        };
        let mut methods: Vec<_> = totals.methods.into_iter().map(method).collect();
        methods.sort_by_cached_key(|m| (m.name.to_lowercase(), m.id));
        Ok(Self {
            cash: money(totals.cash_minor),
            methods,
            count: totals.count,
            open: OpenPayments {
                count: totals.open,
                total: money(totals.open_minor),
            },
            look: totals.look,
        })
    }
}

impl MethodRef {
    /// Those that are on or that something was paid by, by name.
    pub async fn used(list: &PaymentList, names: &MethodNames) -> laravel::Result<Vec<Self>> {
        let used = names.used(&list.rows).await?.into_iter();
        let mut used: Vec<_> = used
            .map(|id| Self {
                id,
                name: names.of(id).to_owned(),
            })
            .collect();
        used.sort_by_cached_key(|m| (m.name.to_lowercase(), m.id));
        Ok(used)
    }
}

/// The shift, day or shifts that the payments are of.
#[derive(Debug, Serialize)]
pub struct WithinResource {
    /// Whose; none for everyone's.
    pub attendant: Option<String>,
    /// What the method had taken when the shift closed.
    pub at_closing: Option<MoneyResource>,
}

impl WithinResource {
    /// None unless `of` is a figure.
    pub async fn new(
        of: &Of,
        paid_by: Option<PaidBy>,
        show: Show,
        currency: &str,
    ) -> laravel::Result<Option<Self>> {
        let Of::Figure(within) = of else {
            return Ok(None);
        };
        let (attendant, at_closing) = match within {
            Within::Shift(shift) => (Some(shift.opened_by), at_closing(shift, paid_by).await?),
            Within::Period { attendant, .. } => (*attendant, None),
            Within::Day { owner, .. } => (*owner, None),
        };
        Ok(Some(Self {
            attendant: User::names(attendant).await?.into_values().next(),
            // A part of the payments is not to be compared with the whole.
            at_closing: at_closing
                .filter(|_| show == Show::All)
                .map(|minor| MoneyResource::new(Money(minor), currency)),
        }))
    }
}

async fn at_closing(shift: &Shift, paid_by: Option<PaidBy>) -> laravel::Result<Option<i64>> {
    match paid_by {
        None => Ok(None),
        Some(PaidBy::Cash) => Ok(shift.expected_minor.map(|e| e - shift.float_minor)),
        Some(PaidBy::Method(id)) => ShiftMethodTotal::at_closing(shift, id).await,
    }
}
