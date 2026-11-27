//! The owner's screens (005): server-rendered pages on the API's port, each a client of the API
//! in process (research R1, R2).

pub mod assets;
pub mod client;
pub mod labels;
pub mod pages;
pub mod time;

use std::ops::Deref;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::{Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;

use crate::api::AppState;

pub struct UiInner {
    pub app: AppState,
    /// `api::router`, built once; pages call it with `oneshot`.
    pub api: Router,
}

#[derive(Clone)]
pub struct Ui(pub Arc<UiInner>);

impl Deref for Ui {
    type Target = UiInner;
    fn deref(&self) -> &UiInner {
        &self.0
    }
}

/// The screens' routes. No fallback: the API router's fallback answers unknown paths, and
/// axum refuses to merge two fallbacks.
pub fn router(state: AppState) -> Router {
    let ui = Ui(Arc::new(UiInner {
        api: crate::api::router(state.clone()),
        app: state,
    }));
    let pages = pages::routes().layer(middleware::from_fn(csrf));
    Router::new()
        .route("/assets/{file}", get(assets::serve))
        .merge(pages)
        .with_state(ui)
}

/// Refuses a `POST` sent from another site (research R4). Browsers send `Sec-Fetch-Site`;
/// older ones send `Origin`, which must name this host.
async fn csrf(req: Request, next: Next) -> Response {
    if req.method() == Method::POST && !same_site(&req) {
        return pages::error_page(
            StatusCode::FORBIDDEN,
            "Refused",
            "This form was sent from another site, so it was refused.",
        );
    }
    next.run(req).await
}

fn same_site(req: &Request) -> bool {
    let h = req.headers();
    if let Some(site) = h.get("sec-fetch-site") {
        return matches!(site.to_str(), Ok("same-origin" | "none"));
    }
    let Some(origin) = h.get(header::ORIGIN) else {
        return true;
    };
    let origin_host = origin
        .to_str()
        .ok()
        .and_then(|o| o.split_once("://"))
        .map(|(_, rest)| rest);
    let host = h.get(header::HOST).and_then(|v| v.to_str().ok());
    origin_host.is_some() && origin_host == host
}
