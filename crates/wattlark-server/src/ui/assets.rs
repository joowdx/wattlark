//! CSS and JS compiled into the binary (005 research R6). URLs carry a content hash, so they
//! can be cached forever and a new build is never served a stale file.

use std::sync::LazyLock;

use axum::extract::Path;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

struct Asset {
    name: &'static str,
    ext: &'static str,
    mime: &'static str,
    bytes: &'static [u8],
    hash: String,
}

static ASSETS: LazyLock<Vec<Asset>> = LazyLock::new(|| {
    let mk = |name, ext, mime, bytes: &'static [u8]| Asset {
        name,
        ext,
        mime,
        bytes,
        hash: hex::encode(&Sha256::digest(bytes)[..4]),
    };
    vec![
        mk(
            "ui",
            "css",
            "text/css; charset=utf-8",
            include_bytes!("../../assets/ui.css"),
        ),
        mk(
            "ui",
            "js",
            "text/javascript; charset=utf-8",
            include_bytes!("../../assets/ui.js"),
        ),
    ]
});

/// `/assets/ui.1a2b3c4d.css` for `asset_url("ui.css")`.
pub fn asset_url(file: &str) -> String {
    let (name, ext) = file.rsplit_once('.').unwrap_or((file, ""));
    ASSETS
        .iter()
        .find(|a| a.name == name && a.ext == ext)
        .map(|a| format!("/assets/{}.{}.{}", a.name, a.hash, a.ext))
        .unwrap_or_else(|| format!("/assets/{file}"))
}

pub async fn serve(Path(file): Path<String>) -> Response {
    let mut parts = file.split('.');
    let found = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(n), Some(h), Some(e), None) => ASSETS
            .iter()
            .find(|a| a.name == n && a.hash == h && a.ext == e),
        _ => None,
    };
    match found {
        Some(a) => (
            [
                (header::CONTENT_TYPE, HeaderValue::from_static(a.mime)),
                (
                    header::CACHE_CONTROL,
                    HeaderValue::from_static("public, max-age=31536000, immutable"),
                ),
                (
                    header::X_CONTENT_TYPE_OPTIONS,
                    HeaderValue::from_static("nosniff"),
                ),
            ],
            a.bytes,
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
            "not found",
        )
            .into_response(),
    }
}
