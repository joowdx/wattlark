//! The entry data and the check of what was read from receipts (026 US5). It is in the entry of its
//! payment, and only when there is a row: entries from before 026 have none.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{ChainStatus, ReceiptDetail};
use crate::services::ledger::{Entry, broken, unrecorded};

pub fn receipt_data(detail: &ReceiptDetail) -> Value {
    json!({
        "reference": detail.reference,
        "instapay": detail.instapay,
        "instapay_key": detail.instapay_key,
        "read_day": detail.read_day,
        "read_time": detail.read_time,
        "account": detail.account,
        "account_name": detail.account_name,
        "fee_minor": detail.fee_minor,
        "state": detail.state,
        "account_fits": detail.account_fits,
        "date_fits": detail.date_fits,
    })
}

/// The rows not yet compared, by sale and later payment.
pub(super) struct Receipts(HashMap<(Uuid, Option<Uuid>), ReceiptDetail>);

impl Receipts {
    pub(super) async fn of_sales() -> laravel::Result<Self> {
        let details = ReceiptDetail::query().filter(ReceiptDetail::payment_id.is_null());
        Ok(Self::by_payment(details.get().await?))
    }

    pub(super) async fn of_later_payments() -> laravel::Result<Self> {
        let details = ReceiptDetail::query().filter(ReceiptDetail::payment_id.is_not_null());
        Ok(Self::by_payment(details.get().await?))
    }

    fn by_payment(details: Vec<ReceiptDetail>) -> Self {
        let details = details.into_iter();
        Self(details.map(|d| ((d.sale_id, d.payment_id), d)).collect())
    }

    /// Whether `entry` has the row of its payment as stored, or neither is there.
    pub(super) fn take(
        &mut self,
        sale: Uuid,
        payment: Option<Uuid>,
        entry: &Entry,
    ) -> Result<(), ChainStatus> {
        let told = entry.data.get("receipt");
        match (self.0.remove(&(sale, payment)), told) {
            (None, None) => Ok(()),
            (Some(row), None) => Err(unrecorded("receipt_details", row.id)),
            (Some(row), Some(told)) if *told == receipt_data(&row) => Ok(()),
            (_, Some(_)) => Err(broken(entry.id)),
        }
    }

    /// A row of no payment.
    pub(super) fn left(self) -> Result<(), ChainStatus> {
        let row = self.0.into_values().next();
        row.map_or(Ok(()), |row| Err(unrecorded("receipt_details", row.id)))
    }
}
