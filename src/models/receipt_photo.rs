use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{LaterPayment, Sale, SalePolicy, User};

/// How long after the money was taken a photo is kept and shown: 90 days (015 FR-036).
pub const PHOTO_KEPT_MS: i64 = 90 * 86_400_000;

/// The stored photo of the receipt of a sale, or of a later payment for it. The file is erased after
/// [`PHOTO_KEPT_MS`]; this row stays.
#[model]
pub struct ReceiptPhoto {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    /// The `LaterPayment` it shows; None for the sale itself.
    pub payment_id: Option<Uuid>,
    /// On the disk `receipts`.
    pub path: String,
    /// The size of the file.
    pub bytes: i64,
    pub arrived_ms: i64,
    pub erased_ms: Option<i64>,

    #[belongs_to]
    pub sale: BelongsTo<Sale>,
    #[belongs_to]
    pub payment: BelongsTo<Option<LaterPayment>>,
}

/// Where the photo of a sale's receipt is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoState {
    /// The sale has none.
    #[default]
    None,
    /// Still on the tablet.
    Waiting,
    Here,
    /// It arrived, but its file is gone.
    Missing,
    /// Its time is over.
    Erased,
}

/// What a receipt's photo belongs to: a sale paid at once, or a later payment.
#[derive(Clone, Copy, Debug)]
pub struct Receipt<'a> {
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub payment_id: Option<Uuid>,
    pub photo_sha256: Option<&'a str>,
    /// When the money was taken.
    pub taken_ms: i64,
}

impl Receipt<'_> {
    /// The id its photo is found by.
    pub fn id(&self) -> Uuid {
        self.payment_id.unwrap_or(self.sale_id)
    }

    /// Whether the photo of money taken then is no longer kept or shown.
    pub const fn is_past(&self, now_ms: i64) -> bool {
        self.taken_ms <= now_ms - PHOTO_KEPT_MS
    }
}

impl<'a> From<&'a Sale> for Receipt<'a> {
    fn from(sale: &'a Sale) -> Self {
        Self {
            shop_id: sale.shop_id,
            sale_id: sale.id,
            payment_id: None,
            photo_sha256: sale.photo_sha256.as_deref(),
            taken_ms: sale.ts_ms,
        }
    }
}

impl<'a> From<&'a LaterPayment> for Receipt<'a> {
    fn from(payment: &'a LaterPayment) -> Self {
        Self {
            shop_id: payment.shop_id,
            sale_id: payment.sale_id,
            payment_id: Some(payment.id),
            photo_sha256: payment.photo_sha256.as_deref(),
            taken_ms: payment.ts_ms,
        }
    }
}

/// The owner sees every photo, an attendant those of their own sales while the shift is open
/// (AS8-9).
pub struct ReceiptPhotoPolicy;

#[policy]
impl ReceiptPhotoPolicy {
    pub async fn view(user: &User, sale: &Sale) -> laravel::Result<Access> {
        if user.is_owner() || sale.recorded_by == user.id {
            SalePolicy::view(user, sale).await
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}
