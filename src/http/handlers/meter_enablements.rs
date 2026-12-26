//! `POST /meters/{meter}/enable` stores an enablement; `/disable` destroys it (005 Meters page).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::meter_enablements;
use crate::http::handlers::meters;
use crate::models::{Meter, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Redirect> {
    let meter = meter_enablements::enable(user.id, meter, &recorder, clock.wall_ms()).await?;
    inertia::flash("success", "Meter enabled.")?;
    Ok(redirect!(meters::index, shop = meter.shop_id))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Redirect> {
    let meter = meter_enablements::disable(user.id, meter, &recorder, clock.wall_ms()).await?;
    inertia::flash("success", "Meter disabled. It is no longer recorded.")?;
    Ok(redirect!(meters::index, shop = meter.shop_id))
}
