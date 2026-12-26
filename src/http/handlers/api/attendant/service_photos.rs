use laravel::http::{Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::receipt_photos::Delivery;
use crate::actions::service_photos;
use crate::http::guards::PhoneTokens;
use crate::http::handlers::jpeg;
use crate::http::requests::service_photos::StoreServicePhoto;
use crate::models::{ServicePhoto, ServicePhotoPolicy, ServicePhotoState, User};
use crate::services::service_photos as files;
use crate::support::now_ms;

pub async fn store(input: ValidRequest<StoreServicePhoto>) -> laravel::Result<StatusCode> {
    let phone = PhoneTokens::phone_or_revoked(input.request()).await?;
    let photo = input.photo.bytes().await?.into();
    let delivery = service_photos::store(&phone, &input.key, photo, now_ms()).await?;
    Ok(match delivery {
        Delivery::Stored => StatusCode::CREATED,
        Delivery::Known => StatusCode::OK,
    })
}

/// Every attendant of the shop sees the photos, also without a shift (021 AS4-5). A file that was
/// changed is not shown as the customer's.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    photo: ServicePhoto,
) -> laravel::Result<Response> {
    user.authorize(ServicePhotoPolicy::view_in_app, &photo)
        .await?;
    let (picture, state) = files::large(&photo).await?.or_abort(404)?;
    if state == ServicePhotoState::Changed {
        laravel::abort!(404);
    }
    Ok(jpeg(picture))
}
