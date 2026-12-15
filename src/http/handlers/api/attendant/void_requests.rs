use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::void_requests;
use crate::http::guards::current_session;
use crate::http::requests::voids::StoreVoidRequest;
use crate::models::{Sale, User};
use crate::support::now_ms;

#[derive(Serialize)]
struct AppVoidRequest {
    id: laravel::str::Uuid,
    sale_id: laravel::str::Uuid,
    reason: String,
    ts_ms: i64,
}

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
        now_ms(),
    )
    .await?;
    let body = AppVoidRequest {
        id: request.id,
        sale_id: request.sale_id,
        reason: request.reason,
        ts_ms: request.ts_ms,
    };
    Ok((StatusCode::CREATED, Json(body)).into_response())
}
