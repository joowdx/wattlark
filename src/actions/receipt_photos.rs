//! A receipt's photo arrives from the tablet after its sale (015 US8, research R12) or its later
//! payment (014).

use laravel::http::StatusCode;
use laravel::storage::Bytes;

use super::{Refusal, phone_records};
use crate::models::{HeldDecision, LaterPayment, Phone, Receipt, Sale};
use crate::services::receipt_photos;
use crate::support::sha256_hex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Stored,
    /// It arrived before; the answer was lost on the way.
    Known,
}

const LONGEST_TEXT: usize = 20 * 1024;

/// Stores `photo` of the sale or the payment that `phone` recorded under `key`, with the start of the
/// `text` read from it.
pub async fn store(
    phone: &Phone,
    key: &str,
    photo: Bytes,
    text: Option<&str>,
    now_ms: i64,
) -> laravel::Result<Delivery> {
    let sale = Sale::recorded_on(phone.id, key).await?;
    let payment = match sale {
        Some(_) => None,
        None => LaterPayment::recorded_on(phone.id, key).await?,
    };
    let receipt = sale.as_ref().map(Receipt::from);
    let Some(receipt) = receipt.or(payment.as_ref().map(Receipt::from)) else {
        return Err(no_sale(phone, key).await?);
    };
    let sha256 = match receipt.photo_sha256 {
        Some(sha256) if !receipt.is_past(now_ms) => sha256,
        _ => return Err(not_needed()),
    };
    if sha256 != sha256_hex(&photo) {
        let message = "This is not the photo the sale was recorded with.";
        return Err(Refusal::conflict("photo_differs", "photo", message));
    }
    let text = text.map(|text| &text[..text.floor_char_boundary(LONGEST_TEXT)]);
    let new = receipt_photos::keep(&receipt, photo, text, now_ms).await?;
    Ok(if new {
        Delivery::Stored
    } else {
        Delivery::Known
    })
}

/// Why there is no sale: its record was refused or came before a rebuild, or did not arrive or is
/// still held.
pub(super) async fn no_sale(phone: &Phone, key: &str) -> laravel::Result<laravel::Error> {
    let record = phone_records::known(phone.id, key).await?;
    let unneeded = match record {
        Some(record) => HeldDecision::refused(record.id).await?,
        None => phone_records::came_earlier(phone.id, key).await?,
    };
    Ok(if unneeded {
        not_needed()
    } else {
        let message = "This sale has not arrived yet.";
        Refusal::error(StatusCode::NOT_FOUND, "sale_unknown", None, message)
    })
}

pub(super) fn not_needed() -> laravel::Error {
    let message = "The photo of this sale is not needed.";
    Refusal::error(StatusCode::GONE, "not_needed", None, message)
}
