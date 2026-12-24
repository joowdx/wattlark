use laravel::prelude::*;

use crate::http::resources::AppMachineStates;
use crate::models::{Shop, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn index(
    Authenticated(user): Authenticated<User>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<AppMachineStates>> {
    let shop = Shop::find_or_fail(user.shop_id.or_abort(403)?).await?;
    let live = recorder.live().snapshot();
    let states = AppMachineStates::load(&shop, &live, clock.wall_ms()).await?;
    Ok(Json(states))
}
