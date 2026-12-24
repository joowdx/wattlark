//! How a sale was paid and what its receipt says (015 contracts/owner-web.md "Sale marks"), the same
//! for a stored sale and a held one.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::{MethodRef, MoneyResource};
use crate::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use crate::models::{
    HeldDecision, Payment, PaymentMethodVersion, PhoneRecord, PhotoState, RefSource, Sale, Shop,
};
use crate::services::old_details::MethodHistory;
use crate::services::receipt_photos;
use crate::support::{Money, now_ms};

#[derive(Clone, Debug, Serialize)]
pub struct SalePaymentResource {
    pub payment: Payment,
    /// The method as it was named when the sale was made; None for cash.
    pub method: Option<MethodRef>,
    pub reference: Option<String>,
    pub ref_source: Option<RefSource>,
    /// What the photo said, when the number was corrected.
    pub ref_read: Option<String>,
    pub photo: PhotoState,
    /// The amount read from the receipt, when it is not the sale's total.
    pub receipt_amount: Option<MoneyResource>,
    /// The owner had changed what the method shows before the sale was made.
    pub old_details: bool,
    /// The owner deleted the method before this sale arrived.
    pub deleted_method: bool,
}

impl SalePaymentResource {
    /// The payments of `sales`, by sale.
    pub async fn many(sales: &[Sale], currency: &str) -> laravel::Result<HashMap<Uuid, Self>> {
        let versions = PaymentMethodVersion::of_sales(sales).await?;
        let history = MethodHistory::of(versions.values()).await?;
        let photos = receipt_photos::states(sales, now_ms()).await?;
        let payment = |sale: &Sale| Self {
            payment: sale.payment,
            method: sale.version_in(&versions).map(MethodRef::from),
            old_details: sale
                .version_in(&versions)
                .is_some_and(|used| history.were_old(used, sale.ts_ms)),
            deleted_method: sale
                .version_in(&versions)
                .is_some_and(|used| history.is_deleted(used)),
            reference: sale.payment_ref.clone(),
            ref_source: sale.ref_source,
            ref_read: sale.ref_read.clone(),
            photo: photos.get(&sale.id).copied().unwrap_or(PhotoState::None),
            receipt_amount: differing(sale.amount_read_minor, sale.total_minor, currency),
        };
        Ok(sales.iter().map(|s| (s.id, payment(s))).collect())
    }

    /// The payment of the sale of `total_minor` in the held `record`, which is no sale yet.
    pub(super) async fn held(
        shop: &Shop,
        record: &PhoneRecord,
        payment: NewPayment,
        total_minor: i64,
    ) -> laravel::Result<Self> {
        let NewPayment::Method {
            version,
            reference,
            photo,
        } = payment
        else {
            return Ok(Self::cash());
        };
        let version = PaymentMethodVersion::find(version).await?;
        let version = version.filter(|v| v.shop_id == shop.id);
        let (reference, ref_source, ref_read) = match reference {
            Some(NewReference {
                number,
                source,
                read,
            }) => (Some(number), Some(source), read),
            None => (None, None, None),
        };
        let history = MethodHistory::of(&version).await?;
        let amount_read = photo.as_ref().and_then(|p| p.amount_minor);
        Ok(Self {
            payment: Payment::Method,
            method: version.as_ref().map(MethodRef::from),
            deleted_method: version
                .as_ref()
                .is_some_and(|used| history.is_deleted(used)),
            old_details: version.is_some_and(|used| history.were_old(&used, record.made_ms)),
            reference,
            ref_source,
            ref_read,
            photo: held_photo(record, photo.as_ref()).await?,
            receipt_amount: differing(amount_read, total_minor, &shop.currency),
        })
    }

    const fn cash() -> Self {
        Self {
            payment: Payment::Cash,
            method: None,
            reference: None,
            ref_source: None,
            ref_read: None,
            photo: PhotoState::None,
            receipt_amount: None,
            old_details: false,
            deleted_method: false,
        }
    }
}

fn differing(read: Option<i64>, total: i64, currency: &str) -> Option<MoneyResource> {
    let read = read.filter(|&read| read != total)?;
    Some(MoneyResource::new(Money(read), currency))
}

/// The tablet keeps the photo until the record is decided; nobody needs that of a refused one.
async fn held_photo(record: &PhoneRecord, photo: Option<&NewPhoto>) -> laravel::Result<PhotoState> {
    if photo.is_none() {
        return Ok(PhotoState::None);
    }
    Ok(if HeldDecision::refused(record.id).await? {
        PhotoState::None
    } else {
        PhotoState::Waiting
    })
}
