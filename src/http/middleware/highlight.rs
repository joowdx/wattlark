use laravel::http::{Next, Request, Response, middleware};
use laravel::view;

/// The cookie the page's own script writes, so it is not encrypted (011 contracts/routes.md).
pub const HIGHLIGHT_COOKIE: &str = "accent";

/// Gives the root view the browser's highlight colour, so a page has it from its first byte. Anything
/// but the known words is green, and what the browser sent is never printed.
#[middleware]
pub async fn share_highlight(request: Request, next: Next) -> Response {
    let accent = match request.cookie(HIGHLIGHT_COOKIE).as_deref() {
        Some("amber") => "amber",
        Some("sky") => "sky",
        _ => "green",
    };
    view::share("accent", accent);
    next.run(request).await
}
