//! Steps the owner marks on an order (014 US2, US3).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::{Made, queue_steps};
use crate::http::requests::orders::StoreSteps;
use crate::http::resources::MarkedStep;
use crate::models::{Order, User};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreSteps>,
) -> laravel::Result<Redirect> {
    let made = Made::at(clock.wall_ms());
    let entries = queue_steps::mark(&user, &order, input.steps()?, None, &made).await?;
    if let Some(marked) = MarkedStep::of(&order, &entries).await? {
        inertia::flash("step", marked)?;
    }
    Ok(Redirect::back())
}
