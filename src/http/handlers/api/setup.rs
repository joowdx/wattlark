//! First run: the owner account. Only from the server itself until an owner exists (middleware).

use laravel::auth::Auth;
use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::setup;
use crate::http::resources::UserResource;
use crate::models::User;
use crate::services::{Clock, Secret};

/// Login 3–64 characters without surrounding whitespace; password at least 10 (compat.md §4).
#[laravel::input]
#[validate(anyone)]
pub struct StoreOwner {
    #[validate(required, min_length(3), max_length(64))]
    pub login: String,
    #[validate(required, min_length(10))]
    pub password: String,
}

pub async fn store(
    auth: Auth<User>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreOwner>,
) -> laravel::Result<Created<UserResource>> {
    let user =
        setup::create_owner(input.login, Secret::new(input.password), clock.wall_ms()).await?;
    auth.login(&user).await?;
    Ok(Created(user.into()))
}
