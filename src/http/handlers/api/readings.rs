use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::Refusal;
use crate::http::resources::{ReadingMinuteResource, ReadingResource};
use crate::models::{Plug, RAW_KEPT_MS, Reading, ReadingMinute, User};
use crate::services::Clock;

const MAX_SPAN_MS: i64 = 86_400_000;

#[laravel::query]
pub struct ReadingQuery {
    pub device_id: i64,
    pub from_ms: i64,
    pub to_ms: i64,
}

/// One plug's readings over at most a day; minute summaries once raw readings may be pruned.
pub async fn index(
    _: Authenticated<User>,
    clock: Inject<dyn Clock>,
    Query(q): Query<ReadingQuery>,
) -> laravel::Result<Json<Value>> {
    if q.to_ms <= q.from_ms {
        return Err(Refusal::invalid("to_ms", "must be after from_ms"));
    }
    if q.to_ms - q.from_ms > MAX_SPAN_MS {
        return Err(Refusal::invalid("to_ms", "the span is limited to 24 hours"));
    }
    Plug::find(q.device_id).await?.or_abort(404)?;
    let body = if q.from_ms < clock.wall_ms() - RAW_KEPT_MS {
        let rows = ReadingMinute::between(q.device_id, q.from_ms, q.to_ms).await?;
        json!(
            rows.into_iter()
                .map(ReadingMinuteResource::from)
                .collect::<Vec<_>>()
        )
    } else {
        let rows = Reading::between(q.device_id, q.from_ms, q.to_ms).await?;
        json!(
            rows.into_iter()
                .map(ReadingResource::from)
                .collect::<Vec<_>>()
        )
    };
    Ok(Json(body))
}
