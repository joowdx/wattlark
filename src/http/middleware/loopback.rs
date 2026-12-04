use laravel::http::{Next, Request, Response, StatusCode, middleware};

use crate::actions::Refusal;

/// Setup is done on the server machine itself (001 FR-013), before anything else is checked.
#[middleware]
pub async fn loopback_only(request: Request, next: Next) -> laravel::Result<Response> {
    if !request.ip().is_loopback() {
        return Err(Refusal::error(
            StatusCode::FORBIDDEN,
            "not_local",
            None,
            "setup is only allowed from the server machine",
        ));
    }
    Ok(next.run(request).await)
}
