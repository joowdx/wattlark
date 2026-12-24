//! The photo of a sale's receipt (015 US8), for the owner and for the app.

use laravel::http::Response;
use laravel::prelude::*;

use crate::models::{ReceiptPhotoPolicy, Sale, User};
use crate::services::receipt_photos;
use crate::support::now_ms;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    sale: Sale,
) -> laravel::Result<Response> {
    user.authorize(ReceiptPhotoPolicy::view, &sale).await?;
    let photo = receipt_photos::shown(&sale, now_ms())
        .await?
        .or_abort(404)?;
    Ok(photo
        .with_header("content-type", "image/jpeg")
        .with_header("cache-control", "no-store")
        .into_response())
}
