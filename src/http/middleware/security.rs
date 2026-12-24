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
    let mut response = next
        .run(request)
        .await
        .with_header("referrer-policy", "same-origin")
        .with_header("cache-control", "no-store");
    if let Some(csp) = csp {
        response = response.with_header("content-security-policy", csp);
    }
    response
}
