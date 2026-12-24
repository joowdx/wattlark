//! Which payment methods were used, so that they can be turned off but not deleted (015 research R17).

use std::collections::HashSet;

use laravel::str::Uuid;
use serde_json::Value;

use super::held_records;
use crate::models::{LaterPayment, PaymentMethodVersion, PhoneRecord, Sale};

/// The methods of `shop` that a sale, voided or not, a later payment, undone or not, or a record
/// that waits for the owner names.
pub async fn used(shop: Uuid) -> laravel::Result<HashSet<Uuid>> {
    let sold = Sale::query()
        .filter(Sale::shop_id.eq(shop))
        .filter(Sale::payment_version_id.is_not_null())
        .select_column(Sale::payment_version_id);
    let paid_later = LaterPayment::query()
        .filter(LaterPayment::shop_id.eq(shop))
        .filter(LaterPayment::payment_version_id.is_not_null())
        .select_column(LaterPayment::payment_version_id);
    let waiting = held_records::undecided(shop).await?;
    let waiting: Vec<Uuid> = waiting.iter().filter_map(version_in).collect();
    let named = PaymentMethodVersion::id.is_in(sold)
        | PaymentMethodVersion::id.is_in(paid_later)
        | PaymentMethodVersion::id.is_in(waiting);
    let versions = PaymentMethodVersion::query()
        .filter(PaymentMethodVersion::shop_id.eq(shop))
        .filter(named);
    let versions = versions.get().await?;
    Ok(versions.into_iter().map(|v| v.method_id).collect())
}

/// The version that `record` names, of whatever kind it is and also when the rest cannot be read.
fn version_in(record: &PhoneRecord) -> Option<Uuid> {
    let sent: Value = serde_json::from_str(&record.payload).ok()?;
    sent["data"]["version_id"].as_str()?.parse().ok()
}
