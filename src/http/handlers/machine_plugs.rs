//! The plug on a machine (005 AS3-2, AS3-3): put one on, take it off (no `device_id`), or with
//! `move=1` move it from the machine holding it, which the page confirms first.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::machine_plugs;
use crate::http::handlers::machines;
use crate::models::{Machine, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMachinePlug {
    pub device_id: Option<i64>,
    #[serde(rename = "move")]
    pub move_it: Option<bool>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachinePlug>,
) -> laravel::Result<Redirect> {
    let now = clock.wall_ms();
    match input.device_id {
        Some(plug) if input.move_it == Some(true) => {
            machine_plugs::move_to(user.id, &machine, plug, now, &recorder).await?
        }
        plug => machine_plugs::set(user.id, &machine, plug, now, &recorder).await?,
    };
    let done = match input.device_id {
        Some(_) => "Plug assigned.",
        None => "Plug taken off.",
    };
    inertia::flash("success", done)?;
    Ok(redirect!(machines::index, machine.shop_id))
}
