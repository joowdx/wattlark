//! Daily retention of receipts' photos (015 FR-036): 90 days after its sale a photo's file is
//! erased. The sale, its number and the photo's hash stay.

use crate::models::{PHOTO_KEPT_MS, ReceiptPhoto, Sale};
use crate::services::receipt_photos;

/// Erases every photo whose time is over; returns how many. A file that cannot be erased is tried
/// again the next day and does not stop the others.
pub async fn run(now_ms: i64) -> laravel::Result<u64> {
    let over = Sale::ts_ms.le(now_ms - PHOTO_KEPT_MS);
    let photos = ReceiptPhoto::query()
        .filter(ReceiptPhoto::erased_ms.is_null())
        .has_where(ReceiptPhoto::sale, over)
        .get()
        .await?;
    let mut erased = 0;
    for photo in photos {
        match receipt_photos::erase(&photo, now_ms).await {
            Ok(()) => erased += 1,
            Err(error) => tracing::warn!(sale = %photo.sale_id, %error, "receipt photo not erased"),
        }
    }
    Ok(erased)
}
