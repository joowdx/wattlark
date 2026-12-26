use laravel::prelude::*;

use crate::actions::accounts::PasswordServices;
use crate::actions::meter_passwords;
use crate::actions::sign_ins::Tried;
use crate::http::requests::meters::UpdateMeterPassword;
use crate::http::resources::{MeterRow, MeterSources, SavedPassword};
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
) -> laravel::Result<Json<SavedPassword<MeterRow>>> {
    let now_ms = clock.wall_ms();
    let with = PasswordServices {
        drivers: &drivers,
        secrets: &secrets,
        recorder: &recorder,
    };
    let password = Secret::new(input.password);
    let (meter, tried) = meter_passwords::set(user.id, &meter, password, with, now_ms).await?;
    let from = MeterSources {
        drivers: &drivers,
        live: &recorder.live().snapshot(),
        now_ms,
    };
    let of = MeterRow::load(meter.id, from).await?;
    let tried = tried == Tried::Taken;
    Ok(Json(SavedPassword { of, tried }))
}
