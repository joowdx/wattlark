use laravel::http::{Next, Request, Response, middleware};

use crate::actions::Refusal;
use crate::http::guards::app_version as sent_version;

/// The oldest app build the server still answers (research R8).
pub const MIN_APP_VERSION: i64 = 14;

/// Refuses an app older than [`MIN_APP_VERSION`] and tells every caller which API it speaks, so
/// the app can refuse a server it does not understand (FR-020).
#[middleware]
pub async fn supported_app(request: Request, next: Next) -> laravel::Result<Response> {
    let response = match sent_version(&request) {
        Some(version) if version >= MIN_APP_VERSION => next.run(request).await,
        _ => return Err(Refusal::app_outdated()),
    };
    Ok(response.with_header("x-wattlark-api", "1"))
}
