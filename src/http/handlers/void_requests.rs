//! Void requests (003 US3): an attendant or the owner asks to void a sale from the counter, and
//! the owner lists what waits for an answer.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::void_requests;
use crate::http::requests::voids::StoreVoidRequest;
use crate::http::resources::VoidRequestRow;
use crate::models::{Sale, Shop, User};
use crate::services::Clock;

pub async fn index(Authenticated(user): Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let requests = VoidRequestRow::for_shop(&shop, &user).await?;
    Ok(inertia::render(
        "VoidRequests",
        props! { requests => requests },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    sale: Sale,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreVoidRequest>,
) -> laravel::Result<Redirect> {
    void_requests::request(&user, &sale, &input.reason, None, clock.wall_ms()).await?;
    let done = if user.is_owner() {
        "Sale voided."
    } else {
        "Void requested. The owner will answer it."
    };
    inertia::flash("success", done)?;
    Ok(Redirect::back())
}
