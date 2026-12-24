//! The photo of the receipt of a sale (015 US8) or of a later payment (014), for the owner and for
//! the app.

use laravel::http::Response;
use laravel::prelude::*;

use crate::models::{Receipt, ReceiptPhotoPolicy, Sale, User};
use crate::services::receipt_photos;
use crate::support::now_ms;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    sale: Sale,
) -> laravel::Result<Response> {
    user.authorize(ReceiptPhotoPolicy::view, &sale).await?;
    jpeg((&sale).into()).await
}

pub(super) async fn jpeg(receipt: Receipt<'_>) -> laravel::Result<Response> {
    let photo = receipt_photos::shown(&receipt, now_ms()).await?;
    Ok(photo
        .or_abort(404)?
        .with_header("content-type", "image/jpeg")
        .with_header("cache-control", "no-store")
        .into_response())
}
