//! What was read from the photo of a receipt, for the owner (026 US5).

use serde::Serialize;

use super::MoneyResource;
use crate::services::payment_rows::PaymentRow;
use crate::support::Money;

#[derive(Clone, Debug, Serialize)]
pub struct ReceiptInfo {
    pub amount: Option<MoneyResource>,
    /// `YYYY-MM-DD` and `HH:MM`, as printed.
    pub day: Option<String>,
    pub time: Option<String>,
    pub reference: Option<String>,
    pub instapay: Option<String>,
    pub account: Option<String>,
    pub account_name: Option<String>,
}

impl ReceiptInfo {
    /// None when nothing was read.
    pub(super) fn of(row: &PaymentRow, currency: &str) -> Option<Self> {
        let read = row.has_details || row.amount_read_minor.is_some();
        let money = |minor| MoneyResource::new(Money(minor), currency);
        read.then(|| Self {
            amount: row.amount_read_minor.map(money),
            day: row.read_day.clone(),
            time: row.read_time.clone(),
            reference: row.read_reference.clone(),
            instapay: row.instapay.clone(),
            account: row.account.clone(),
            account_name: row.account_name.clone(),
        })
    }
}
