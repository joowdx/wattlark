use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::{Event, EventFilter, EventKind, GapCause, Shop, User};

#[laravel::query]
pub struct EventQuery {
    pub shop_id: Uuid,
    pub machine_id: Option<Uuid>,
    pub device_id: Option<Uuid>,
    pub kind: Option<EventKind>,
    pub cause: Option<GapCause>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub before_id: Option<Uuid>,
    #[default = 100]
    #[validate(min_value(1), max_value(500))]
    pub limit: i64,
}

/// The shop's events, newest first.
pub async fn index(
    _: Authenticated<User>,
    Query(q): Query<EventQuery>,
) -> laravel::Result<Json<Vec<Event>>> {
    Shop::find(q.shop_id).await?.or_abort(404)?;
    let events = Event::page(EventFilter {
        shop: q.shop_id,
        machine: q.machine_id,
        plug: q.device_id,
        kind: q.kind,
        cause: q.cause,
        from_ms: q.from_ms,
        to_ms: q.to_ms,
        before_id: q.before_id,
        limit: q.limit,
    })
    .await?;
    Ok(Json(events))
}
