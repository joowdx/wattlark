use laravel::http::StatusCode;
use laravel::validation::ValidRequest;

use crate::actions::receipt_photos::{self, Delivery};
use crate::http::guards::PhoneTokens;
use crate::http::requests::receipt_photos::StoreReceiptPhoto;
use crate::support::now_ms;

pub use crate::http::handlers::receipt_photos::show;

pub async fn store(input: ValidRequest<StoreReceiptPhoto>) -> laravel::Result<StatusCode> {
    let phone = PhoneTokens::phone_or_revoked(input.request()).await?;
    let photo = input.photo.bytes().await?.into();
    let delivery =
        receipt_photos::store(&phone, &input.key, photo, input.text.as_deref(), now_ms()).await?;
    Ok(match delivery {
        Delivery::Stored => StatusCode::CREATED,
        Delivery::Known => StatusCode::OK,
    })
}
