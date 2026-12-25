//! The meter on a machine (005 AS3-2, AS3-3): put one on, take it off (`channel_id` empty), or with
//! `move=1` move it from the machine holding it, which the page confirms first. Back to the page it
//! was done on: Setup › Machines, or Status (019 AS4-4).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::machine_channels;
use crate::http::requests::machine_channels::UpdateMachineChannel;
use crate::models::{Machine, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachineChannel>,
) -> laravel::Result<Redirect> {
    machine_channels::change(
        user.id,
        &machine,
        input.channel_id,
        input.move_it,
        clock.wall_ms(),
        &recorder,
    )
    .await?;
    let done = match input.channel_id {
        Some(_) => format!("Meter fitted to {}.", machine.name),
        None => "Meter taken off.".to_owned(),
    };
    inertia::flash("success", done)?;
    Ok(Redirect::back())
}
