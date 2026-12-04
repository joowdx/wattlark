//! `POST /devices/{id}/enable` stores an enablement; `/disable` destroys it.

use laravel::prelude::*;

use crate::actions::plug_enablements;
use crate::http::resources::PlugResource;
use crate::models::{Plug, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    plug: Plug,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<PlugResource>> {
    let plug = plug_enablements::enable(user.id, plug, &recorder, clock.wall_ms()).await?;
    Ok(Json(PlugResource::load(plug).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    plug: Plug,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<PlugResource>> {
    let plug = plug_enablements::disable(user.id, plug, &recorder, clock.wall_ms()).await?;
    Ok(Json(PlugResource::load(plug).await?))
}
