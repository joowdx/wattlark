//! `POST /plugs/{plug}/enable` stores an enablement; `/disable` destroys it (005 Plugs page).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::plug_enablements;
use crate::http::handlers::plugs;
use crate::models::{Plug, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    plug: Plug,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Redirect> {
    let plug = plug_enablements::enable(user.id, plug, &recorder, clock.wall_ms()).await?;
    inertia::flash("success", "Plug enabled.")?;
    Ok(redirect!(plugs::index, shop = plug.shop_id))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    plug: Plug,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Redirect> {
    let plug = plug_enablements::disable(user.id, plug, &recorder, clock.wall_ms()).await?;
    inertia::flash("success", "Plug disabled. It is no longer recorded.")?;
    Ok(redirect!(plugs::index, shop = plug.shop_id))
}
