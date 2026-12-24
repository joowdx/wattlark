use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::sessions::SignedIn;
use crate::actions::phone_sessions;
use crate::http::guards::PhoneTokens;
use crate::http::requests::sessions::ResumeSession;
use crate::support::now_ms;

/// A sign-in made without the server gets its session (013 research R6).
pub async fn store(input: ValidRequest<ResumeSession>) -> laravel::Result<Response> {
    let request = input.request();
    // A revoked tablet's sign-ins have ended, which tells the app why.
    let phone = PhoneTokens::phone_or_revoked(request).await?;
    let signed = phone_sessions::resume(
        &phone,
        input.sign_in_id,
        input.sign_in_key.clone(),
        request.ip(),
        now_ms(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(SignedIn::from(signed))).into_response())
}
