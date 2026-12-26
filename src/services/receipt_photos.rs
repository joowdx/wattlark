//! The files of receipts' photos and where each one is (015 research R13).

use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::storage::{self, Bytes, Disk, NotFound};
use laravel::str::Uuid;

use crate::models::{PhotoState, Receipt, ReceiptPhoto};
use crate::support::transaction;

fn disk() -> laravel::Result<Disk> {
    storage::disk("receipts")
}

/// Where the text of the photo at `path` is.
fn text_path(path: &str) -> String {
    format!("{}.txt", path.trim_end_matches(".jpg"))
}

async fn of(receipt: &Receipt<'_>) -> laravel::Result<Option<ReceiptPhoto>> {
    ReceiptPhoto::query()
        .filter(ReceiptPhoto::sale_id.eq(receipt.sale_id))
        .filter(ReceiptPhoto::payment_id.eq(receipt.payment_id))
        .first()
        .await
}

/// Stores the photo of `receipt`: the file first, so that a row always had one. False when it was
/// here already, also when it arrives twice at once. `text` is what the app read from it; a photo that
/// was here keeps the one it had.
pub async fn keep(
    receipt: &Receipt<'_>,
    photo: Bytes,
    text: Option<&str>,
    now_ms: i64,
) -> laravel::Result<bool> {
    let path = format!("{}/{}.jpg", receipt.shop_id, receipt.id());
    let bytes = photo.len() as i64;
    if let Some(text) = text
        && of(receipt).await?.is_none()
    {
        disk()?.put(&text_path(&path), text.to_owned()).await?;
    }
    disk()?.put(&path, photo).await?;
    transaction::write(async || {
        if of(receipt).await?.is_some() {
            return Ok(false);
        }
        create!(ReceiptPhoto {
            sale_id: receipt.sale_id,
            payment_id: receipt.payment_id,
            shop_id: receipt.shop_id,
            path: path,
            bytes: bytes,
            arrived_ms: now_ms,
        })
        .await?;
        Ok(true)
    })
    .await
}

/// The photo of `receipt`; None when there is none to show.
pub async fn shown(receipt: &Receipt<'_>, now_ms: i64) -> laravel::Result<Option<Bytes>> {
    if receipt.is_past(now_ms) {
        return Ok(None);
    }
    let Some(photo) = of(receipt).await? else {
        return Ok(None);
    };
    match disk()?.get(&photo.path).await {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.is::<NotFound>() => Ok(None),
        Err(error) => Err(error),
    }
}

/// Erases the file of `photo` and its text, and notes when.
pub async fn erase(photo: &ReceiptPhoto, now_ms: i64) -> laravel::Result<()> {
    disk()?.delete(&text_path(&photo.path)).await?;
    disk()?.delete(&photo.path).await?;
    let row = ReceiptPhoto::query().filter(ReceiptPhoto::id.eq(photo.id));
    update!(row {
        erased_ms: Some(now_ms)
    })
    .await?;
    Ok(())
}

/// Where the photo of each of `receipts` is, by its id.
pub async fn states(
    receipts: &[Receipt<'_>],
    now_ms: i64,
) -> laravel::Result<HashMap<Uuid, PhotoState>> {
    let with_photo = receipts.iter().filter(|r| r.photo_sha256.is_some());
    let photos: HashMap<Uuid, ReceiptPhoto> = ReceiptPhoto::query()
        .filter(ReceiptPhoto::sale_id.is_in(with_photo.map(|r| r.sale_id).collect::<Vec<_>>()))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.payment_id.unwrap_or(p.sale_id), p))
        .collect();
    let mut states = HashMap::new();
    for receipt in receipts {
        let photo = photos.get(&receipt.id());
        states.insert(receipt.id(), state(receipt, photo, now_ms).await?);
    }
    Ok(states)
}

async fn state(
    receipt: &Receipt<'_>,
    photo: Option<&ReceiptPhoto>,
    now_ms: i64,
) -> laravel::Result<PhotoState> {
    if receipt.photo_sha256.is_none() {
        return Ok(PhotoState::None);
    }
    if receipt.is_past(now_ms) {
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
