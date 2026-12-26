//! The file of a photo that a sale or a later change names: from the tablet it arrives after it (021
//! FR-009, FR-016), and on the web it is a draft that the page names (research R9).

use std::iter::once;

use laravel::storage::Bytes;
use laravel::str::Uuid;

use super::Refusal;
use super::receipt_photos::{Delivery, no_sale, not_needed};
use super::sales::NewLine;
use crate::models::{Phone, Sale, ServicePhoto, ServicePhotoChange};
use crate::services::settled::{self, KEPT_MS};
use crate::services::{photo_drafts, service_photos};
use crate::support::pictures::photo;
use crate::support::sha256_hex;

/// A photo as light as one from a tablet, with the small one for lists.
pub struct LightPhoto {
    pub sha256: String,
    large: Bytes,
    small: Bytes,
}

impl LightPhoto {
    /// None when `large` is not a light photo.
    pub async fn read(large: Bytes) -> Option<Self> {
        let small = photo::small(large.to_vec()).await?.into();
        let sha256 = sha256_hex(&large);
        Some(Self {
            sha256,
            large,
            small,
        })
    }
}

/// The drafts of `shop` that `lines` name, each once. One that is gone is refused at its place.
pub async fn chosen(shop: Uuid, lines: &[NewLine]) -> laravel::Result<Vec<LightPhoto>> {
    let mut files: Vec<LightPhoto> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let parts = line.parts.iter().enumerate();
        let parts = parts.map(|(j, part)| (format!("lines.{i}.parts.{j}"), &part.taken));
        for (field, taken) in once((format!("lines.{i}"), &line.taken)).chain(parts) {
            for (k, photo) in taken.photos.iter().enumerate() {
                if files.iter().all(|file| file.sha256 != photo.sha256) {
                    files.push(draft(shop, &photo.sha256, format!("{field}.photos.{k}")).await?);
                }
            }
        }
    }
    Ok(files)
}

/// The draft with this fingerprint, which the page names at `field`.
pub async fn draft(shop: Uuid, sha256: &str, field: String) -> laravel::Result<LightPhoto> {
    let file = match photo_drafts::find(shop, sha256).await? {
        Some(file) => LightPhoto::read(file).await,
        None => None,
    };
    file.ok_or_else(|| Refusal::lacking("photo_gone", field, "Choose this photo again."))
}

/// Keeps the files of the photos that came with `sale`, or with the later `change` of them, each for
/// every line it was taken for.
pub async fn keep(
    sale: Uuid,
    change: Option<Uuid>,
    files: impl IntoIterator<Item = LightPhoto>,
    now_ms: i64,
) -> laravel::Result<()> {
    let mut photos = ServicePhoto::of_sales([sale]).await?;
    photos.retain(|photo| photo.change_id == change);
    for file in files {
        let of_file = photos.iter().filter(|photo| photo.sha256 == file.sha256);
        let of_file: Vec<ServicePhoto> = of_file.cloned().collect();
        service_photos::keep(&of_file, file.large, file.small, now_ms).await?;
    }
    Ok(())
}

/// Stores `large` for every photo with its fingerprint that came with the sale, or the change, that
/// `phone` recorded under `key`.
pub async fn store(
    phone: &Phone,
    key: &str,
    large: Bytes,
    now_ms: i64,
) -> laravel::Result<Delivery> {
    let (sale, change) = named(phone, key).await?;
    if is_over(sale, now_ms).await? {
        return Err(not_needed());
    }
    let sha256 = sha256_hex(&large);
    let mut photos = ServicePhoto::of_sales([sale]).await?;
    photos.retain(|photo| photo.change_id == change && photo.sha256 == sha256);
    if photos.is_empty() {
        return Err(differs("This is not a photo that was recorded."));
    }
    let Some(file) = LightPhoto::read(large).await else {
        return Err(differs("This is not a photo from the app."));
    };
    let new = service_photos::keep(&photos, file.large, file.small, now_ms).await?;
    Ok(if new {
        Delivery::Stored
    } else {
        Delivery::Known
    })
}

/// The sale, and the change of its photos, that the record `key` of `phone` made.
async fn named(phone: &Phone, key: &str) -> laravel::Result<(Uuid, Option<Uuid>)> {
    if let Some(sale) = Sale::recorded_on(phone.id, key).await? {
        return Ok((sale.id, None));
    }
    match ServicePhotoChange::recorded_on(phone.id, key).await? {
        Some(change) => Ok((change.sale_id, Some(change.id))),
        None => Err(no_sale(phone, key).await?),
    }
}

/// Whether the photos of `sale` would be erased by now.
async fn is_over(sale: Uuid, now_ms: i64) -> laravel::Result<bool> {
    let settled = settled::since(&[sale]).await?;
    let settled_ms = settled.get(&sale);
    Ok(settled_ms.is_some_and(|ms| ms + KEPT_MS <= now_ms))
}

fn differs(message: &str) -> laravel::Error {
    Refusal::conflict("photo_differs", "photo", message)
}
