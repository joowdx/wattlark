use laravel::http::{NoContent, StatusCode};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::actions::phone_sessions;
use crate::http::guards::{PhoneTokens, current_session};
use crate::http::requests::sessions::StoreSession;
use crate::http::resources::Named;
use crate::models::IDLE_LIMIT_MS;
use crate::support::now_ms;

#[derive(Serialize)]
pub(super) struct SignedIn {
    session_token: String,
    user: Named,
    idle_limit_ms: i64,
    sign_in_id: Option<Uuid>,
    sign_in_key: String,
}

impl From<phone_sessions::SignedIn> for SignedIn {
    fn from(signed: phone_sessions::SignedIn) -> Self {
        Self {
            session_token: signed.token,
            user: Named::from(&signed.user),
            idle_limit_ms: IDLE_LIMIT_MS,
            sign_in_id: signed.session.sign_in_id,
            sign_in_key: signed.sign_in_key,
        }
    }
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
    Ok((StatusCode::CREATED, Json(SignedIn::from(signed))).into_response())
}

pub async fn destroy(request: Request) -> laravel::Result<NoContent> {
    let session = current_session(&request).await?;
    phone_sessions::sign_out(&session, now_ms()).await?;
    Ok(NoContent)
}
