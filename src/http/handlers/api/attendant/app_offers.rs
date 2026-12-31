//! What an app may become with this server (031 contracts/attendant-api.md). It answers an app that
//! is refused elsewhere and a device before enrolment, so nothing about the shop is in it.

use laravel::http::Response;
use laravel::prelude::*;

use crate::http::resources::AppAnswer;
use crate::services::{OfferedApp, releases};

pub async fn show(app: Inject<OfferedApp>) -> laravel::Result<Response> {
    let answer = AppAnswer::new(app.get(), releases::newer().await?);
    Ok(Json(answer)
        .into_response()
        .with_header("cache-control", "no-store"))
}
