use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::phone_sessions;
use crate::http::guards::{PhoneTokens, current_session};
use crate::http::requests::sessions::StoreSession;
use crate::http::resources::Named;
use crate::models::IDLE_LIMIT_MS;
use crate::support::now_ms;

#[derive(Serialize)]
struct SignedIn {
    session_token: String,
    user: Named,
    idle_limit_ms: i64,
}

pub async fn store(input: ValidRequest<StoreSession>) -> laravel::Result<Response> {
    let request = input.request();
    let phone = PhoneTokens::phone(request).await?;
    let signed = phone_sessions::sign_in(
        &phone,
        &input.username,
        &input.password,
        request.ip(),
        now_ms(),
    )
    .await?;
    let body = SignedIn {
        session_token: signed.token,
        user: Named::from(&signed.user),
        idle_limit_ms: IDLE_LIMIT_MS,
    };
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

pub async fn destroy(request: Request) -> laravel::Result<NoContent> {
    let session = current_session(&request).await?;
    phone_sessions::sign_out(&session, now_ms()).await?;
    Ok(NoContent)
}
