//! `POST /shifts/{shift}/closing`: the owner counts the drawer and closes the shift (003 AS1-5).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::{Made, shift_closings};
use crate::http::requests::shifts::CloseShift;
use crate::models::{Shift, User};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shift: Shift,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<CloseShift>,
) -> laravel::Result<Redirect> {
    let closed = shift_closings::close(
        &user,
        &shift,
        input.counted(),
        None,
        &Made::at(clock.wall_ms()),
    )
    .await?;
    inertia::flash("success", "Shift closed.")?;
    Ok(Redirect::to(format!("/shifts/{}", closed.id)))
}
