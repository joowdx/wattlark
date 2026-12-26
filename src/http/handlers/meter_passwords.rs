//! A meter's own password (022 AS1-4), then back to the page that asked.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::accounts::PasswordServices;
use crate::actions::meter_passwords;
use crate::http::requests::meters::UpdateMeterPassword;
use crate::models::{Meter, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Secret, SecretBox};

pub async fn update(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateMeterPassword>,
) -> laravel::Result<Redirect> {
    let with = PasswordServices {
        drivers: &drivers,
        secrets: &secrets,
        recorder: &recorder,
    };
    let password = Secret::new(input.password);
    let (_, tried) = meter_passwords::set(user.id, &meter, password, with, clock.wall_ms()).await?;
    inertia::flash("success", saved(tried))?;
    Ok(Redirect::back())
}

/// What the owner is told after a password was saved.
pub fn saved(tried: bool) -> &'static str {
    match tried {
        true => "Password saved.",
        false => "Password saved. No meter answered, so it could not be tried.",
    }
}
