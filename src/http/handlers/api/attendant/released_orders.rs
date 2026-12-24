use laravel::prelude::*;

use crate::http::guards::current_session;
use crate::http::resources::{AppOrder, AppReader, AppReleasedOrders};
use crate::models::{Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, QueueNews};

pub async fn index(
    Authenticated(user): Authenticated<User>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    news: Inject<QueueNews>,
    request: Request,
) -> laravel::Result<Json<AppReleasedOrders>> {
    let shop = Shop::find_or_fail(user.shop_id.or_abort(403)?).await?;
    // Read first: a change made meanwhile is asked for again.
    let released_revision = news.released_revision(shop.id);
    let reader = AppReader {
        shop: &shop,
        phone: current_session(&request).await?.phone_id,
        live: &recorder.live().snapshot(),
        now_ms: clock.wall_ms(),
    };
    let orders = AppOrder::released(&reader).await?;
    Ok(Json(AppReleasedOrders {
        released_revision,
        orders,
    }))
}
