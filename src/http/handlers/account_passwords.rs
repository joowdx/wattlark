//! Enter an account's password again (005 AS3-5, and AS1-9 from the Meters page), then back to
//! the page that asked.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::accounts::{self, PasswordServices};
use crate::http::handlers::api::account_passwords::UpdateAccountPassword;
use crate::http::handlers::meter_passwords::saved;
use crate::models::{Account, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Secret, SecretBox};

pub async fn update(
    Authenticated(user): Authenticated<User>,
    account: Account,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateAccountPassword>,
) -> laravel::Result<Redirect> {
    let with = PasswordServices {
        drivers: &drivers,
        secrets: &secrets,
        recorder: &recorder,
    };
    let password = Secret::new(input.password);
    let (_, tried) =
        accounts::set_password(user.id, &account, password, with, clock.wall_ms()).await?;
    inertia::flash("success", saved(tried))?;
    Ok(Redirect::back())
}
