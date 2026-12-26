use laravel::prelude::*;

use crate::actions::accounts::{self, PasswordServices};
use crate::actions::sign_ins::Tried;
use crate::http::resources::{AccountResource, SavedPassword};
use crate::models::{Account, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Secret, SecretBox};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccountPassword {
    #[validate(required)]
    pub password: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    account: Account,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateAccountPassword>,
) -> laravel::Result<Json<SavedPassword<AccountResource>>> {
    let with = PasswordServices {
        drivers: &drivers,
        secrets: &secrets,
        recorder: &recorder,
    };
    let password = Secret::new(input.password);
    let (account, tried) =
        accounts::set_password(user.id, &account, password, with, clock.wall_ms()).await?;
    let of = account.into();
    let tried = tried == Tried::Taken;
    Ok(Json(SavedPassword { of, tried }))
}
