//! The picture of a shop's own icon, for anyone: the sign-in page shows it too (020
//! contracts/routes.md).

use laravel::http::Response;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::ShopIcon;

/// Another picture has another address, so a browser never needs to ask for this one again.
const KEPT: &str = "private, max-age=31536000, immutable";
/// An SVG that is opened by itself runs nothing and asks for nothing.
const HARMLESS: &str = "default-src 'none'; style-src 'unsafe-inline'; img-src data:; sandbox";

pub async fn show(Params((shop, version)): Params<(Uuid, String)>) -> laravel::Result<Response> {
    let icon = ShopIcon::at(shop, &version).await?.or_abort(404)?;
    Ok(icon
        .picture
        .with_header("content-type", icon.kind.content_type())
        .with_header("cache-control", KEPT)
        .with_header("content-security-policy", HARMLESS)
        .into_response())
}
