use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, StatusCode, middleware};
use laravel::prelude::*;

use crate::actions::Refusal;
use crate::http::api_errors;
use crate::http::handlers::sessions;
use crate::models::User;

pub const NOT_FOR_ATTENDANTS: &str = "Not available for attendant accounts";

/// Closes the owner's screens and the whole `/api` to attendants (003 research R12). A web page
/// answers `403` on the `Error` page, which links an attendant to their counter.
#[middleware]
pub async fn owner_only(request: Request, next: Next) -> laravel::Result<Response> {
    let user = request.user::<User>().await?;
    if user.is_some_and(|u| u.is_attendant()) {
        if api_errors::is_api(&request) {
            return Err(Refusal::error(
                StatusCode::FORBIDDEN,
                "forbidden",
                None,
                NOT_FOR_ATTENDANTS,
            ));
        }
        laravel::abort!(403, "Not available for attendant accounts");
    }
    Ok(next.run(request).await)
}

/// Signs out a disabled account on its next request (003 AS2-3). Disabling deletes the stored
/// sessions too; this also covers sessions kept outside the table and the remember-me cookie.
#[middleware]
pub async fn enabled_only(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|u| !u.enabled) {
        auth.logout().await?;
        return Ok(Redirect::route(sessions::create, ()).into_response());
    }
    Ok(next.run(request).await)
}

const LAST_ACTIVE: &str = "attendant_last_active_ms";
const ATTENDANT_IDLE_MS: i64 = 15 * 60 * 1000;

/// Signs out an attendant idle for 15 minutes (003 AS5-4, research R11); their open shift stays
/// open. The owner keeps the session lifetime.
#[middleware]
pub async fn attendant_idle(
    auth: Auth<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|u| u.is_attendant()) {
        let now = laravel::now().timestamp().as_millisecond();
        let last: Option<i64> = session.get(LAST_ACTIVE);
        if last.is_some_and(|t| now - t >= ATTENDANT_IDLE_MS) {
            session.forget(LAST_ACTIVE);
            auth.logout().await?;
            return Ok(Redirect::route(sessions::create, ()).into_response());
        }
        session.put(LAST_ACTIVE, now);
    }
    Ok(next.run(request).await)
}
