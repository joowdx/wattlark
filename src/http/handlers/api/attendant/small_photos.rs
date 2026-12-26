//! The photos of what a customer left as the app's lists show them (021 AS4-5).

use laravel::http::Response;
use laravel::prelude::*;

use crate::http::handlers::jpeg;
use crate::models::{ServicePhoto, ServicePhotoPolicy, User};
use crate::services::service_photos;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    photo: ServicePhoto,
) -> laravel::Result<Response> {
    user.authorize(ServicePhotoPolicy::view_in_app, &photo)
        .await?;
    Ok(jpeg(service_photos::small(&photo).await?.or_abort(404)?))
}
