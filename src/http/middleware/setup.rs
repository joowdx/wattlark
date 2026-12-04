use laravel::http::{IntoResponse, Next, Redirect, Request, Response, middleware};

use crate::http::handlers::{sessions, setup};
use crate::models::User;

/// Until the owner exists every owner screen leads to setup (005 FR-001).
#[middleware]
pub async fn setup_done(request: Request, next: Next) -> laravel::Result<Response> {
    if !User::query().exists().await? {
        return Ok(Redirect::route(setup::show, ()).into_response());
    }
    Ok(next.run(request).await)
}

/// Once the owner exists the setup screen leads to sign-in (005 AS1-1).
#[middleware]
pub async fn setup_pending(request: Request, next: Next) -> laravel::Result<Response> {
    if User::query().exists().await? {
        return Ok(Redirect::route(sessions::create, ()).into_response());
    }
    Ok(next.run(request).await)
}
