use laravel::http::StatusCode;
use laravel::validation::ValidRequest;

use crate::actions::receipt_photos::Delivery;
use crate::actions::service_photos;
use crate::http::guards::PhoneTokens;
use crate::http::requests::service_photos::StoreServicePhoto;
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
