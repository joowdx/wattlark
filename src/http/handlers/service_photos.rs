//! The photos of what a customer left, for the owner (021 US5).

use laravel::http::Response;
use laravel::prelude::*;

use super::jpeg;
use crate::models::{ServicePhoto, ServicePhotoPolicy, ServicePhotoState, User};
use crate::services::service_photos;

/// The header `x-photo-state` says whether it is still the picture taken for the sale.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    photo: ServicePhoto,
) -> laravel::Result<Response> {
    user.authorize(ServicePhotoPolicy::view, &photo).await?;
    let (picture, state) = service_photos::large(&photo).await?.or_abort(404)?;
    let state = match state {
        ServicePhotoState::Changed => "changed",
        _ => "here",
    };
    Ok(jpeg(picture).with_header("x-photo-state", state))
}
