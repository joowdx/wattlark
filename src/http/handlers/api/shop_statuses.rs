use laravel::prelude::*;

use crate::http::resources::ShopStatusResource;
use crate::models::{Shop, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn show(
    _: Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
) -> laravel::Result<Json<ShopStatusResource>> {
    let live = recorder.live().snapshot();
    let status = ShopStatusResource::load(&shop, &live, clock.wall_ms()).await?;
    Ok(Json(status))
}
