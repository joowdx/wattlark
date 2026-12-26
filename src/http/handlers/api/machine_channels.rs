use laravel::prelude::*;

use crate::actions::machine_channels;
use crate::http::requests::machine_channels::UpdateMachineChannel;
use crate::http::resources::MachineResource;
use crate::models::{Machine, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachineChannel>,
) -> laravel::Result<Json<MachineResource>> {
    machine_channels::change(
        user.id,
        &machine,
        input.channel_id,
        input.move_it,
        clock.wall_ms(),
        &recorder,
    )
    .await?;
    Ok(Json(MachineResource::load(machine).await?))
}
