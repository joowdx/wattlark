//! `POST /shops/{shop}/shifts`: open the shop's shift with a float (003 AS1-1, AS1-7).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::shifts;
use crate::http::handlers::counters;
use crate::http::requests::shifts::OpenShift;
use crate::models::{Shop, User};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<OpenShift>,
) -> laravel::Result<Redirect> {
    counters::own_shop(&user, &shop)?;
    shifts::open(&user, shop.id, input.float(), clock.wall_ms()).await?;
    inertia::flash("success", "Shift opened.")?;
    Ok(redirect!(counters::show, shop.id))
}
