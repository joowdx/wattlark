//! Enter an account's password again (005 AS3-5, and AS1-9 from the Meters page), then back to
//! the page that asked.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::accounts;
use crate::http::handlers::api::account_passwords::UpdateAccountPassword;
use crate::models::{Account, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Secret, SecretBox};

pub async fn update(
    Authenticated(user): Authenticated<User>,
    account: Account,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateAccountPassword>,
) -> laravel::Result<Redirect> {
    let password = Secret::new(input.password);
    accounts::set_password(
        user.id,
        &account,
        password,
        &secrets,
        &recorder,
        clock.wall_ms(),
    )
    .await?;
    inertia::flash("success", "Password saved.")?;
    Ok(Redirect::back())
}
