use laravel::http::{IntoResponse, Method, Next, Redirect, Request, Response, middleware};

use crate::actions;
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

/// Until the owner exists other machines get only setup, so the app's addresses that ask for no
/// sign-in are refused too (023 AS3-4).
#[middleware]
pub async fn owner_exists(request: Request, next: Next) -> laravel::Result<Response> {
    if !User::query().exists().await? {
        return Err(actions::setup::not_set_up());
    }
    Ok(next.run(request).await)
}

/// Once the owner exists the setup screen leads to sign-in (005 AS1-1), and a form sent too late
/// is refused (023 AS3-3).
#[middleware]
pub async fn setup_pending(request: Request, next: Next) -> laravel::Result<Response> {
    if User::query().exists().await? {
        if !matches!(*request.method(), Method::GET | Method::HEAD) {
            return Err(actions::setup::already_set_up());
        }
        return Ok(Redirect::route(sessions::create, ()).into_response());
    }
    Ok(next.run(request).await)
}
