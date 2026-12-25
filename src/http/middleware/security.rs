use laravel::http::{Next, Request, Response, middleware};
use laravel::view;

/// The headers the framework does not add: a nonce-based CSP outside debug mode (Vite's dev
/// server is another origin), no referrer to any other site, and no caching of shop data. Our own pages
/// name themselves, so a refused form goes back to its page and not to the last one loaded in full.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let csp = (!laravel::config().app.debug).then(|| {
        let nonce = laravel::str::random(32);
        view::use_csp_nonce(&nonce);
        format!(
            "default-src 'self'; script-src 'self' 'nonce-{nonce}'; \
             style-src 'self' 'nonce-{nonce}'; img-src 'self' data:; connect-src 'self'; \
             font-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; \
             frame-ancestors 'none'"
        )
    });
    let response = next
        .run(request)
        .await
        .with_header("referrer-policy", "same-origin");
    let response = unless_its_own(response, "cache-control", "no-store");
    match csp {
        Some(csp) => unless_its_own(response, "content-security-policy", &csp),
        None => response,
    }
}

/// An answer that says itself how long it is kept, or what it may do, stays as it is.
fn unless_its_own(response: Response, name: &str, value: &str) -> Response {
    if response.headers().contains_key(name) {
        return response;
    }
    response.with_header(name, value)
}
