use laravel::prelude::*;

use crate::actions::accounts;
use crate::http::resources::AccountResource;
use crate::models::{Account, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Secret, SecretBox};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccountPassword {
    #[validate(required)]
    pub password: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    account: Account,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateAccountPassword>,
) -> laravel::Result<Json<AccountResource>> {
    let password = Secret::new(input.password);
    let account = accounts::set_password(
        user.id,
        &account,
        password,
        &secrets,
        &recorder,
        clock.wall_ms(),
    )
    .await?;
    Ok(Json(account.into()))
}
