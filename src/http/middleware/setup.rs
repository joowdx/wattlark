use laravel::http::{IntoResponse, Next, Redirect, Request, Response, middleware};

use crate::models::User;

/// Until the owner exists every owner screen leads to setup (005 FR-001).
#[middleware]
pub async fn setup_done(request: Request, next: Next) -> laravel::Result<Response> {
    if !User::query().exists().await? {
        return Ok(Redirect::to("/setup").into_response());
    }
    Ok(next.run(request).await)
}
