//! The files of receipts' photos and where each one is (015 research R13).

use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::storage::{self, Bytes, Disk, NotFound};
use laravel::str::Uuid;

use crate::models::{PhotoState, ReceiptPhoto, Sale};
use crate::support::transaction;

fn disk() -> laravel::Result<Disk> {
    storage::disk("receipts")
}

/// The stored photo of the sale itself, not of a later payment for it.
async fn of_sale(sale: Uuid) -> laravel::Result<Option<ReceiptPhoto>> {
    ReceiptPhoto::query()
        .filter(ReceiptPhoto::sale_id.eq(sale))
        .filter(ReceiptPhoto::payment_id.is_null())
        .first()
        .await
}

/// Stores the photo of `sale`: the file first, so that a row always had one. False when it was
/// here already, also when it arrives twice at once.
pub async fn keep(sale: &Sale, photo: Bytes, now_ms: i64) -> laravel::Result<bool> {
    let path = format!("{}/{}.jpg", sale.shop_id, sale.id);
    let bytes = photo.len() as i64;
    disk()?.put(&path, photo).await?;
    transaction::write(async || {
        if of_sale(sale.id).await?.is_some() {
            return Ok(false);
        }
        create!(ReceiptPhoto {
            sale_id: sale.id,
            shop_id: sale.shop_id,
            path: path,
            bytes: bytes,
            arrived_ms: now_ms,
        })
        .await?;
        Ok(true)
    })
    .await
}

/// The photo of `sale`; None when there is none to show.
pub async fn shown(sale: &Sale, now_ms: i64) -> laravel::Result<Option<Bytes>> {
    if sale.is_past_photos(now_ms) {
        return Ok(None);
    }
    let Some(photo) = of_sale(sale.id).await? else {
        return Ok(None);
    };
    match disk()?.get(&photo.path).await {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.is::<NotFound>() => Ok(None),
        Err(error) => Err(error),
    }
}

/// Erases the file of `photo` and notes when.
pub async fn erase(photo: &ReceiptPhoto, now_ms: i64) -> laravel::Result<()> {
    disk()?.delete(&photo.path).await?;
    let row = ReceiptPhoto::query().filter(ReceiptPhoto::id.eq(photo.id));
    update!(row {
        erased_ms: Some(now_ms)
    })
    .await?;
    Ok(())
}

/// Where the photo of each of `sales` is.
pub async fn states(sales: &[Sale], now_ms: i64) -> laravel::Result<HashMap<Uuid, PhotoState>> {
    let with_photo = sales.iter().filter(|s| s.photo_sha256.is_some());
    let photos: HashMap<Uuid, ReceiptPhoto> = ReceiptPhoto::query()
        .filter(ReceiptPhoto::payment_id.is_null())
        .filter(ReceiptPhoto::sale_id.is_in(with_photo.map(|s| s.id).collect::<Vec<_>>()))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.sale_id, p))
        .collect();
    let mut states = HashMap::new();
    for sale in sales {
        states.insert(sale.id, state(sale, photos.get(&sale.id), now_ms).await?);
    }
    Ok(states)
}

async fn state(
    sale: &Sale,
    photo: Option<&ReceiptPhoto>,
    now_ms: i64,
) -> laravel::Result<PhotoState> {
    if sale.photo_sha256.is_none() {
        return Ok(PhotoState::None);
    }
    if sale.is_past_photos(now_ms) {
        return Ok(PhotoState::Erased);
    }
    let Some(photo) = photo else {
        return Ok(PhotoState::Waiting);
    };
    Ok(if disk()?.exists(&photo.path).await? {
        PhotoState::Here
    } else {
        PhotoState::Missing
    })
}
