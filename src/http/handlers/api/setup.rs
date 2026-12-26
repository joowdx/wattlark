//! First run: the owner account, for who has the code from the server's output.

use laravel::auth::Auth;
use laravel::http::Created;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::setup;
use crate::http::requests::setup::StoreOwner;
use crate::http::resources::SessionResource;
use crate::models::User;
use crate::services::{Clock, Secret, SetupCode};

pub async fn store(
    auth: Auth<User>,
    clock: Inject<dyn Clock>,
    codes: Inject<SetupCode>,
    input: ValidRequest<StoreOwner>,
) -> laravel::Result<Created<SessionResource>> {
    let user = setup::complete(
        &codes,
        input.setup_code.as_deref(),
        input.username.clone(),
        Secret::new(input.password.clone()),
        input.request().ip(),
        clock.wall_ms(),
    )
    .await?;
    auth.login(&user).await?;
    Ok(Created(user.into()))
}
