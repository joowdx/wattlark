//! The plug on a machine (005 AS3-2, AS3-3): put one on, take it off (no `device_id`), or with
//! `move=1` move it from the machine holding it, which the page confirms first.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::{Refusal, machine_plugs};
use crate::http::handlers::machines;
use crate::models::{Assignment, Machine, User};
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
    let fitted = match input.device_id {
        Some(plug) if input.move_it == Some(true) => {
            machine_plugs::move_to(user.id, &machine, plug, now, &recorder).await
        }
        plug => machine_plugs::set(user.id, &machine, plug, now, &recorder).await,
    };
    if let Err(error) = fitted {
        return Err(name_the_holder(error, input.device_id).await?);
    }
    let done = match input.device_id {
        Some(_) => "Plug assigned.",
        None => "Plug taken off.",
    };
    inertia::flash("success", done)?;
    Ok(redirect!(machines::index, machine.shop_id))
}

/// A plug held elsewhere is refused with the holder's name, so the owner knows where to take it
/// off or confirms the move.
async fn name_the_holder(
    error: laravel::Error,
    plug: Option<i64>,
) -> laravel::Result<laravel::Error> {
    let held = error
        .downcast_ref::<Refusal>()
        .is_some_and(|r| r.code == "device_assigned_elsewhere");
    let Some(plug) = plug.filter(|_| held) else {
        return Ok(error);
    };
    let Some(open) = Assignment::open_for_plug(plug).await? else {
        return Ok(error);
    };
    let Some(holder) = Machine::find(open.machine_id).await? else {
        return Ok(error);
    };
    Ok(Refusal::conflict(
        "device_assigned_elsewhere",
        "device_id",
        format!(
            "This plug is on {}. Take it off there first, or choose it again and confirm the move.",
            holder.name
        ),
    ))
}
