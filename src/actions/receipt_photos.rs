//! A receipt's photo arrives from the tablet after its sale (015 US8, research R12).

use laravel::http::StatusCode;
use laravel::storage::Bytes;

use super::{Refusal, phone_records};
use crate::models::{HeldDecision, Phone, ReceiptPhoto, Sale};
use crate::services::receipt_photos;
use crate::support::sha256_hex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Stored,
    /// It arrived before; the answer was lost on the way.
    Known,
}

/// Stores `photo` of the sale that `phone` recorded under `key`.
pub async fn store(
    phone: &Phone,
    key: &str,
    photo: Bytes,
    now_ms: i64,
) -> laravel::Result<Delivery> {
    let Some(sale) = Sale::recorded_on(phone.id, key).await? else {
        return Err(no_sale(phone, key).await?);
    };
    let sha256 = match &sale.photo_sha256 {
        Some(sha256) if !sale.is_past_photos(now_ms) => sha256,
        _ => return Err(not_needed()),
    };
    if *sha256 != sha256_hex(&photo) {
        let message = "This is not the photo the sale was recorded with.";
        return Err(Refusal::conflict("photo_differs", "photo", message));
    }
    if ReceiptPhoto::find(sale.id).await?.is_some() {
        return Ok(Delivery::Known);
    }
    receipt_photos::keep(&sale, photo, now_ms).await?;
    Ok(Delivery::Stored)
}

/// Why there is no sale: its record was refused, or did not arrive or is still held.
async fn no_sale(phone: &Phone, key: &str) -> laravel::Result<laravel::Error> {
    let record = phone_records::known(phone.id, key).await?;
    let refused = match record {
        Some(record) => HeldDecision::refused(record.id).await?,
        None => false,
    };
    Ok(if refused {
        not_needed()
    } else {
        let message = "This sale has not arrived yet.";
        Refusal::error(StatusCode::NOT_FOUND, "sale_unknown", None, message)
    })
}

fn not_needed() -> laravel::Error {
    let message = "The photo of this sale is not needed.";
    Refusal::error(StatusCode::GONE, "not_needed", None, message)
}
