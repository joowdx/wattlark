//! Daily retention of receipts' photos (015 FR-036): 90 days after the money was taken a photo's file
//! is erased. The sale or payment, its number and the photo's hash stay.

use crate::models::{LaterPayment, PHOTO_KEPT_MS, ReceiptPhoto, Sale};
use crate::services::receipt_photos;

/// Erases every photo whose time is over; returns how many. A file that cannot be erased is tried
/// again the next day and does not stop the others.
pub async fn run(now_ms: i64) -> laravel::Result<u64> {
    let over = now_ms - PHOTO_KEPT_MS;
    let kept = || ReceiptPhoto::query().filter(ReceiptPhoto::erased_ms.is_null());
    let mut photos = kept()
        .filter(ReceiptPhoto::payment_id.is_null())
        .has_where(ReceiptPhoto::sale, Sale::ts_ms.le(over))
        .get()
        .await?;
    let paid = LaterPayment::ts_ms.le(over);
    photos.extend(kept().has_where(ReceiptPhoto::payment, paid).get().await?);
    let mut erased = 0;
    for photo in photos {
        match receipt_photos::erase(&photo, now_ms).await {
            Ok(()) => erased += 1,
            Err(error) => tracing::warn!(sale = %photo.sale_id, %error, "receipt photo not erased"),
        }
    }
    Ok(erased)
}
