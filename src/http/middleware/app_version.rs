use laravel::http::{Next, Request, Response, middleware};

use crate::actions::Refusal;
use crate::http::guards::app_version as sent_version;
use crate::support::app_version;

/// The oldest app build the server still answers (research R8).
pub const MIN_APP_VERSION: i64 = 14;

/// Whether this server works with an app of that code: never one newer than itself (031 R3).
pub fn is_supported(code: i64) -> bool {
    app_version::code_of(app_version::SERVER)
        .is_some_and(|own| (MIN_APP_VERSION..=own).contains(&code))
}

/// Refuses an app older than [`MIN_APP_VERSION`]. A newer one than [`is_supported`] is answered:
/// refusing it would stop a shop whose server was put back.
#[middleware]
pub async fn supported_app(request: Request, next: Next) -> laravel::Result<Response> {
    match sent_version(&request) {
        Some(version) if version >= MIN_APP_VERSION => Ok(next.run(request).await),
        _ => Err(Refusal::app_outdated()),
    }
}

/// Tells every caller which API the server speaks, so the app can refuse a server it does not
/// understand (FR-020).
#[middleware]
pub async fn api_version(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("x-wattlark-api", "1")
}
