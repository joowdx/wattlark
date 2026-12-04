use laravel::prelude::*;

use crate::actions::machine_plugs;
use crate::http::requests::machine_plugs::UpdateMachinePlug;
use crate::http::resources::MachineResource;
use crate::models::{Machine, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachinePlug>,
) -> laravel::Result<Json<MachineResource>> {
    machine_plugs::change(
        user.id,
        &machine,
        input.device_id,
        input.move_it,
        clock.wall_ms(),
        &recorder,
    )
    .await?;
    Ok(Json(MachineResource::load(machine).await?))
}
