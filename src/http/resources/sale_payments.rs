//! How a sale, or a later payment for one, was paid and what its receipt says (015 contracts/owner-web.md "Sale marks"), the same
//! for a stored sale and a held one.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::{MethodRef, MoneyResource};
use crate::actions::sale_payments::{NewPayment, NewPhoto, NewReference};
use crate::models::{
    HeldDecision, LaterPayment, Payment, PaymentMethodVersion, PhoneRecord, PhotoState, Receipt,
    RefSource, Sale, Shop,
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

/// How the money of a sale, or of a later payment for one, was taken, as it is stored.
pub(super) struct Details<'a> {
    payment: Payment,
    version_id: Option<Uuid>,
    reference: Option<&'a String>,
    ref_source: Option<RefSource>,
    ref_read: Option<&'a String>,
    amount_read_minor: Option<i64>,
    amount_minor: i64,
    receipt: Receipt<'a>,
}

impl<'a> From<&'a Sale> for Details<'a> {
    fn from(sale: &'a Sale) -> Self {
        Self {
            payment: sale.payment,
            version_id: sale.payment_version_id,
            reference: sale.payment_ref.as_ref(),
            ref_source: sale.ref_source,
            ref_read: sale.ref_read.as_ref(),
            amount_read_minor: sale.amount_read_minor,
            amount_minor: sale.total_minor,
            receipt: sale.into(),
        }
    }
}

impl<'a> From<&'a LaterPayment> for Details<'a> {
    fn from(payment: &'a LaterPayment) -> Self {
        Self {
            payment: payment.payment,
            version_id: payment.payment_version_id,
            reference: payment.payment_ref.as_ref(),
            ref_source: payment.ref_source,
            ref_read: payment.ref_read.as_ref(),
            amount_read_minor: payment.amount_read_minor,
            amount_minor: payment.amount_minor,
            receipt: payment.into(),
        }
    }
}

impl<'a> Details<'a> {
    /// What a receipt shows is all that was paid in one go (024 research R9).
    pub(super) async fn of_payments(
        payments: impl Iterator<Item = &'a LaterPayment>,
    ) -> laravel::Result<Vec<Self>> {
        let payments: Vec<_> = payments.collect();
        let read = payments.iter().filter(|p| p.amount_read_minor.is_some());
        let mut rest: HashMap<Uuid, i64> = HashMap::new();
        for row in LaterPayment::with(read.map(|p| p.id)).await? {
            *rest.entry(row.undone_by()).or_default() += row.amount_minor;
        }
        let whole = |payment: &'a LaterPayment| Self {
            amount_minor: payment.amount_minor + rest.get(&payment.id).unwrap_or(&0),
            ..payment.into()
        };
        Ok(payments.into_iter().map(whole).collect())
    }
}

impl SalePaymentResource {
    /// The payments of `sales`, by sale.
    pub async fn many(sales: &[Sale], currency: &str) -> laravel::Result<HashMap<Uuid, Self>> {
        Self::by_receipt(sales.iter().map(Details::from).collect(), currency).await
    }

    /// `taken`, by sale or by later payment.
    pub(super) async fn by_receipt(
        taken: Vec<Details<'_>>,
        currency: &str,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let used = taken.iter().filter_map(|d| d.version_id);
        let versions = PaymentMethodVersion::by_ids(used).await?;
        let history = MethodHistory::of(versions.values()).await?;
        let receipts: Vec<Receipt<'_>> = taken.iter().map(|d| d.receipt).collect();
        let photos = receipt_photos::states(&receipts, now_ms()).await?;
        let payment = |d: Details<'_>| {
            let (id, version) = (
                d.receipt.id(),
                d.version_id.and_then(|id| versions.get(&id)),
            );
            let payment = Self {
                payment: d.payment,
                method: version.map(MethodRef::from),
                old_details: version.is_some_and(|v| history.were_old(v, d.receipt.taken_ms)),
                deleted_method: version.is_some_and(|v| history.is_deleted(v)),
                reference: d.reference.cloned(),
                ref_source: d.ref_source,
                ref_read: d.ref_read.cloned(),
                photo: photos.get(&id).copied().unwrap_or(PhotoState::None),
                receipt_amount: differing(d.amount_read_minor, d.amount_minor, currency),
            };
            (id, payment)
        };
        Ok(taken.into_iter().map(payment).collect())
    }

    /// The payment of the sale of `total_minor` in the held `record`, which is no sale yet.
    pub(super) async fn held(
        shop: &Shop,
        record: &PhoneRecord,
        payment: NewPayment,
        total_minor: i64,
    ) -> laravel::Result<Self> {
        let (version, reference, photo) = match payment {
            NewPayment::Cash => return Ok(Self::plain(Payment::Cash)),
            NewPayment::Later => return Ok(Self::plain(Payment::Later)),
            NewPayment::Method {
                version,
                reference,
                photo,
            } => (version, reference, photo),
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

    /// Cash, or nothing yet.
    pub(super) const fn plain(payment: Payment) -> Self {
        Self {
            payment,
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
