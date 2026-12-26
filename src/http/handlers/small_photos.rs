//! The photos of what a customer left as the lists show them (021 US5).

use laravel::http::Response;
use laravel::prelude::*;

use super::jpeg;
use crate::models::{ServicePhoto, ServicePhotoPolicy, User};
use crate::services::service_photos;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    photo: ServicePhoto,
) -> laravel::Result<Response> {
    user.authorize(ServicePhotoPolicy::view, &photo).await?;
    let picture = service_photos::small(&photo).await?;
    Ok(jpeg(picture.or_abort(404)?))
}
