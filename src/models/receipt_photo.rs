use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Sale, SalePolicy, User};

/// How long after its sale a photo is kept and shown: 90 days (015 FR-036).
pub const PHOTO_KEPT_MS: i64 = 90 * 86_400_000;

/// The stored photo of the receipt of a sale, or of a later payment for it. The file is erased after [`PHOTO_KEPT_MS`]; this row stays.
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
}

/// Where the photo of a sale's receipt is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoState {
    /// The sale has none.
    None,
    /// Still on the tablet.
    Waiting,
    Here,
    /// It arrived, but its file is gone.
    Missing,
    /// Its time is over.
    Erased,
}

impl Sale {
    /// Whether the photo of a sale made at this one's time is no longer kept or shown.
    pub fn is_past_photos(&self, now_ms: i64) -> bool {
        self.ts_ms <= now_ms - PHOTO_KEPT_MS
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
