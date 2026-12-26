use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Answers `401` to a guest who asks for something that is no page. `Authenticate` would remember
/// its address, and signing in would then lead to a photo or to the live stream (005 AS6-1).
#[middleware]
pub async fn pages_for_guests(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !is_page(&request) && auth.user().await?.is_none() {
        laravel::abort!(401);
    }
    Ok(next.run(request).await)
}

/// A browser names HTML when it opens a page; for a picture, a stream or a `fetch` it does not.
fn is_page(request: &Request) -> bool {
    let types = request.acceptable_types();
    types.is_empty() || types.iter().any(|kind| kind == "text/html")
}
