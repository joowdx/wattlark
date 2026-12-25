use laravel::prelude::*;

use crate::actions::meter_states;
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
    let now_ms = clock.wall_ms();
    let state = meter_states::of_shop(&shop, &live, now_ms).await?;
    Ok(Json(ShopStatusResource::new(&shop, state, now_ms)))
}
