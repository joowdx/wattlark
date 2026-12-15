//! `POST /shifts/{shift}/closing`: count the drawer and close the shift (003 AS1-5). An attendant
//! is signed out and sees the summary on the sign-in page.

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::shift_closings;
use crate::http::handlers::sessions;
use crate::http::requests::shifts::CloseShift;
use crate::http::resources::ShiftSummary;
use crate::models::{Shift, Shop, User};
use crate::services::Clock;

pub async fn store(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    shift: Shift,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<CloseShift>,
) -> laravel::Result<Redirect> {
    let now_ms = clock.wall_ms();
    let closed = shift_closings::close(&user, &shift, input.counted(), None, now_ms).await?;
    let shop = Shop::find(closed.shop_id).await?.or_abort(404)?;
    let summary = ShiftSummary::many(std::slice::from_ref(&closed), &shop.currency, now_ms).await?;
    if user.is_attendant() {
        inertia::flash("closing", &summary[0])?;
        inertia::flash("closing_zone", &shop.time_zone)?;
        auth.logout().await?;
        return Ok(Redirect::route(sessions::create, ()));
    }
    inertia::flash("success", "Shift closed.")?;
    Ok(Redirect::to(format!("/shifts/{}", closed.id)))
}
