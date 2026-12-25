use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::actions::readings::{self, History};
use crate::http::resources::{ReadingMinuteResource, ReadingResource};
use crate::models::{MeterChannel, User};
use crate::rules::SpanAtMost;
use crate::services::Clock;

const DAY_MS: i64 = 86_400_000;

#[laravel::query]
pub struct ReadingQuery {
    pub channel_id: Uuid,
    pub from_ms: i64,
    #[validate(
        bail,
        gt(from_ms).message("must be after from_ms"),
        SpanAtMost::after("from_ms", DAY_MS).message("the span is limited to 24 hours"),
    )]
    pub to_ms: i64,
}

/// One channel's readings over at most a day.
pub async fn index(
    _: Authenticated<User>,
    clock: Inject<dyn Clock>,
    Query(q): Query<ReadingQuery>,
) -> laravel::Result<Json<Value>> {
    MeterChannel::find(q.channel_id).await?.or_abort(404)?;
    let body = match readings::history(q.channel_id, q.from_ms, q.to_ms, clock.wall_ms()).await? {
        History::Minutes(rows) => json!(
            rows.into_iter()
                .map(ReadingMinuteResource::from)
                .collect::<Vec<_>>()
        ),
        History::Raw(rows) => json!(
            rows.into_iter()
                .map(ReadingResource::from)
                .collect::<Vec<_>>()
        ),
    };
    Ok(Json(body))
}
