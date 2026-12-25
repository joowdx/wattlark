//! Daily retention of photos. A receipt's file is erased 90 days after the money was taken (015
//! FR-036), and the files of a photo of what a customer left 30 days after its sale was settled (021
//! FR-018). That there was a photo, and its fingerprint, stay.

use std::collections::HashSet;

use laravel::str::Uuid;

use crate::models::{
    LaterPayment, PHOTO_KEPT_MS, ReceiptPhoto, Sale, ServicePhoto, ServicePhotoFile,
};
use crate::services::settled::{self, KEPT_MS};
use crate::services::{receipt_photos, service_photos};

/// Erases every receipt's photo whose time is over; returns how many. A file that cannot be erased is tried
/// again the next day and does not stop the others.
pub async fn of_receipts(now_ms: i64) -> laravel::Result<u64> {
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

/// Erases every photo of what customers left whose time is over, like [`of_receipts`], and the folder of
/// a shop with its last one.
pub async fn of_services(now_ms: i64) -> laravel::Result<u64> {
    let kept = ServicePhotoFile::query().filter(ServicePhotoFile::erased_ms.is_null());
    let kept = kept.get().await?.into_iter().map(|file| file.photo_id);
    let photos = ServicePhoto::query().filter(ServicePhoto::id.is_in(kept));
    let photos = photos.get().await?;
    let sales: HashSet<Uuid> = photos.iter().map(|photo| photo.sale_id).collect();
    let settled = settled::since(&sales.into_iter().collect::<Vec<_>>()).await?;
    let is_over = |photo: &ServicePhoto| {
        let settled_ms = settled.get(&photo.sale_id);
        settled_ms.is_some_and(|ms| ms + KEPT_MS <= now_ms)
    };
    let mut erased = 0;
    let mut shops = HashSet::new();
    for photo in photos.into_iter().filter(is_over) {
        shops.insert(photo.shop_id);
        match service_photos::erase(&photo, now_ms).await {
            Ok(()) => erased += 1,
            Err(error) => tracing::warn!(photo = %photo.id, %error, "service photo not erased"),
        }
    }
    for shop in shops {
        service_photos::leave_no_empty_folder(shop).await?;
    }
    Ok(erased)
}
