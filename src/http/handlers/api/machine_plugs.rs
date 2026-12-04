use laravel::prelude::*;

use crate::actions::machine_plugs;
use crate::http::resources::MachineResource;
use crate::models::{Machine, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

/// `{device_id}` fits that plug; `{device_id: null}` takes the machine's plug off.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMachinePlug {
    #[validate(present)]
    pub device_id: Option<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachinePlug>,
) -> laravel::Result<Json<MachineResource>> {
    machine_plugs::set(
        user.id,
        &machine,
        input.device_id,
        clock.wall_ms(),
        &recorder,
    )
    .await?;
    Ok(Json(MachineResource::load(machine).await?))
}
