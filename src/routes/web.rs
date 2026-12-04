use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::shop_live_feeds;

pub fn routes(route: &mut Router) {
    route.get("/shops/{shop}/live", shop_live_feeds::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
