//! A meter's reading history (001 http-api.md `GET /readings`).

use crate::models::{RAW_KEPT_MS, Reading, ReadingMinute};
use laravel::str::Uuid;

/// Readings over a span: raw while they are all still kept, minute summaries otherwise.
pub enum History {
    Raw(Vec<Reading>),
    Minutes(Vec<ReadingMinute>),
}

/// `meter`'s readings in `[from_ms, to_ms)`, oldest first. A span reaching back past
/// [`RAW_KEPT_MS`] may have lost its raw readings to retention, so it reads the minutes.
pub async fn history(
    meter: Uuid,
    from_ms: i64,
    to_ms: i64,
    now_ms: i64,
) -> laravel::Result<History> {
    Ok(if from_ms < now_ms - RAW_KEPT_MS {
        History::Minutes(ReadingMinute::between(meter, from_ms, to_ms).await?)
    } else {
        History::Raw(Reading::between(meter, from_ms, to_ms).await?)
    })
}
