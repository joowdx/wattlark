use laravel::http::Response;
use laravel::prelude::*;

use crate::models::{ShopIcon, User};

/// The picture that `GET /catalogue` named; another version is a `404` until the next price list.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(version): Params<String>,
) -> laravel::Result<Response> {
    let shop = user.shop_id.or_abort(403)?;
    let icon = ShopIcon::at(shop, &version).await?.or_abort(404)?;
    Ok(icon
        .into_app_picture()
        .with_header("content-type", "image/webp")
        .into_response())
}
