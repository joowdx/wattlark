//! The machines on a meter's channels, saved together (022 AS4-1), then back to the page that
//! asked.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::meter_channels::{self, Fitters};
use crate::http::requests::meters::UpdateMeterChannels;
use crate::models::{Meter, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers};

pub async fn update(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateMeterChannels>,
) -> laravel::Result<Redirect> {
    let with = Fitters {
        drivers: &drivers,
        recorder: &recorder,
    };
    let (wanted, now_ms) = (input.wanted(), clock.wall_ms());
    meter_channels::change(user.id, &meter, &wanted, input.move_it, with, now_ms).await?;
    inertia::flash("success", "Machines saved.")?;
    Ok(Redirect::back())
}
