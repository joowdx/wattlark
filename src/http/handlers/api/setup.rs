//! First run: the owner account, from the server machine only (`loopback_only`).

use laravel::auth::Auth;
use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::setup;
use crate::http::requests::setup::StoreOwner;
use crate::http::resources::SessionResource;
use crate::models::User;
use crate::services::{Clock, Secret};

pub async fn store(
    auth: Auth<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreOwner>,
) -> laravel::Result<Created<SessionResource>> {
    let user =
        setup::create_owner(input.username, Secret::new(input.password), clock.wall_ms()).await?;
    auth.login(&user).await?;
    Ok(Created(user.into()))
}
