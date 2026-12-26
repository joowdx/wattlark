//! How a sale is paid (015), at once or later (014): in cash, or by a version of one of the shop's methods with the
//! reference number it asks for and the photo that number was read from.

use laravel::str::Uuid;

use super::receipt_details::{self, Checked, NewReceipt};
use super::{Made, Refusal};
use crate::models::{
    HeldReason, LaterPayment, Payment, PaymentMethodVersion, RefSource, Sale, SaleState, Shop,
    UndoHistory, VoidHistory,
};
use crate::support::{Money, reference, shop_time};

#[derive(Clone)]
pub enum NewPayment {
    Cash,
    Later,
    Method {
        version: Uuid,
        reference: Option<NewReference>,
        photo: Option<NewPhoto>,
    },
}

#[derive(Clone)]
pub struct NewReference {
    pub number: String,
    pub source: RefSource,
    /// What the photo said, when the attendant corrected it.
    pub read: Option<String>,
}

impl NewReference {
    /// A number that was only spaced or written in other capitals than `read` is not corrected.
    pub fn new(number: String, source: RefSource, read: Option<String>) -> Self {
        let same = read.as_deref().map(reference::key) == Some(reference::key(&number));
        let (source, read) = match source {
            RefSource::Corrected if same => (RefSource::Read, None),
            _ => (source, read),
        };
        Self {
            number,
            source,
            read,
        }
    }
}

/// The photo of a receipt, which arrives after its sale.
#[derive(Clone)]
pub struct NewPhoto {
    pub sha256: String,
    pub amount_minor: Option<i64>,
    /// What else was read from it.
    pub receipt: Option<Box<NewReceipt>>,
}

/// A payment that passed the checks, as the sale stores it.
pub struct Paid {
    pub payment: Payment,
    pub version_id: Option<Uuid>,
    pub reference: Option<String>,
    pub ref_source: Option<RefSource>,
    pub ref_read: Option<String>,
    pub photo_sha256: Option<String>,
    pub amount_read_minor: Option<i64>,
    pub receipt: Option<Checked>,
}

impl Paid {
    /// Cash, or nothing yet.
    const fn plain(payment: Payment) -> Self {
        Self {
            payment,
            version_id: None,
            reference: None,
            ref_source: None,
            ref_read: None,
            photo_sha256: None,
            amount_read_minor: None,
            receipt: None,
        }
    }
}

/// Any version of a method of `shop` is taken, also one the owner has replaced, turned off or
/// deleted since:
/// the customer has paid by then (research R6).
pub async fn check(shop: &Shop, new: &NewPayment, made: &Made) -> laravel::Result<Paid> {
    let (version, reference, photo) = match new {
        NewPayment::Cash => return Ok(Paid::plain(Payment::Cash)),
        NewPayment::Later => return Ok(Paid::plain(Payment::Later)),
        NewPayment::Method {
            version,
            reference,
            photo,
        } => (version, reference, photo),
    };
    let version = PaymentMethodVersion::find(*version)
        .await?
        .filter(|v| v.shop_id == shop.id)
        .ok_or_else(|| Refusal::invalid("version_id", "Pick a payment method of this shop."))?;
    let number = number_for(&version, reference.as_ref())?;
    check_photo(&version, reference.as_ref(), photo.as_ref())?;
    if let Some(number) = &number
        && !made.accepted_despite(HeldReason::ReferenceUsed)
    {
        refuse_used_reference(shop, number, made.arrived_ms).await?;
    }
    let receipt = match photo.as_ref().and_then(|p| p.receipt.clone()) {
        Some(receipt) => receipt_details::check(*receipt, shop, &version, made).await?,
        None => None,
    };
    Ok(Paid {
        payment: Payment::Method,
        version_id: Some(version.id),
        reference: number,
        ref_source: reference.as_ref().map(|r| r.source),
        ref_read: reference.as_ref().and_then(|r| r.read.clone()),
        photo_sha256: photo.as_ref().map(|p| p.sha256.clone()),
        amount_read_minor: photo.as_ref().and_then(|p| p.amount_minor),
        receipt,
    })
}

/// The number to store: there is one exactly when `version` asks for it.
fn number_for(
    version: &PaymentMethodVersion,
    reference: Option<&NewReference>,
) -> laravel::Result<Option<String>> {
    let refuse = |message: &str| Err(Refusal::invalid("reference", message));
    let Some(reference) = reference else {
        return if version.asks_reference {
            refuse("Type the reference number.")
        } else {
            Ok(None)
        };
    };
    if !version.asks_reference {
        return refuse("This payment method takes no reference number.");
    }
    match reference::valid(&reference.number) {
        Some(number) => Ok(Some(number.to_owned())),
        None => refuse("A reference number is 6 to 32 letters and digits."),
    }
}

/// Only a photo can have been read, and only a receipt with a number is photographed.
fn check_photo(
    version: &PaymentMethodVersion,
    reference: Option<&NewReference>,
    photo: Option<&NewPhoto>,
) -> laravel::Result<()> {
    let read = reference.is_some_and(|r| r.source != RefSource::Typed);
    match photo {
        None if read => Err(Refusal::invalid(
            "photo",
            "A number read from a photo needs that photo.",
        )),
        Some(_) if !version.asks_reference => Err(Refusal::invalid(
            "photo",
            "This payment method takes no photo.",
        )),
        _ => Ok(()),
    }
}

/// A reference may be on one live sale of the shop: one with no pending or approved void.
async fn refuse_used_reference(shop: &Shop, reference: &str, now_ms: i64) -> laravel::Result<()> {
    let Some(sale) = live_with_reference(shop.id, reference).await? else {
        return Ok(());
    };
    let when = shop_time::clock_text(sale.ts_ms, now_ms, &shop.time_zone)?;
    Err(Refusal::conflict(
        "reference_used",
        "reference",
        format!(
            "This reference is already on the {} sale of {when}.",
            Money(sale.total_minor).format(&shop.currency)
        ),
    ))
}

/// The live sale of `shop` with this reference, however it is spaced and whatever method it was paid
/// by, at once or later.
pub async fn live_with_reference(shop: Uuid, number: &str) -> laravel::Result<Option<Sale>> {
    let same = || reference::key_of("payment_ref").eq(reference::key(number));
    let later = LaterPayment::query()
        .filter(LaterPayment::shop_id.eq(shop))
        .filter(same())
        .get()
        .await?;
    let undos = UndoHistory::of(later.iter().map(|p| p.id)).await?;
    let undone = |p: &LaterPayment| undos.get(&p.id).is_some_and(|u| u.undone_ms().is_some());
    let standing: Vec<&LaterPayment> = later.iter().filter(|p| !undone(p)).collect();
    // The reference is on the first row, but any row that counts keeps it in use (024 research R9).
    let rows = LaterPayment::with(standing.iter().map(|p| p.id)).await?;
    let paid_later = standing.into_iter().chain(&rows).map(|p| p.sale_id);
    let sales = Sale::query()
        .filter(Sale::shop_id.eq(shop))
        .filter(same() | Sale::id.is_in(paid_later))
        .get()
        .await?;
    let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    Ok(sales.into_iter().find(|sale| {
        let state = voids
            .get(&sale.id)
            .map_or(SaleState::Recorded, VoidHistory::state);
        matches!(state, SaleState::Recorded | SaleState::VoidRejected)
    }))
}
