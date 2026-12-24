use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::{Made, void_requests};
use crate::http::guards::current_session;
use crate::http::requests::voids::StoreVoidRequest;
use crate::http::resources::AppVoidRequest;
use crate::models::{Sale, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    sale: Sale,
    input: ValidRequest<StoreVoidRequest>,
) -> laravel::Result<Response> {
    let session = current_session(input.request()).await?;
    let request = void_requests::request(
        &user,
        &sale,
        &input.reason,
        Some(session.phone_id),
        &Made::now(),
    )
    .await?;
    let body = AppVoidRequest::from(request);
    Ok((StatusCode::CREATED, Json(body)).into_response())
}
