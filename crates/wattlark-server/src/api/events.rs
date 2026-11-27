//! `GET /events` and the query helpers shared with `GET /readings`.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Query, State};
use sqlx::{QueryBuilder, Sqlite};
use wattlark_core::ShopId;
use wattlark_core::witness::{EventKind, GapCause};

use super::{ApiError, AppState};
use crate::auth::Owner;
use crate::store::events::EventRow;

pub const MAX_LIMIT: i64 = 500;
const DEFAULT_LIMIT: i64 = 100;

pub type Params = Query<HashMap<String, String>>;

/// An optional integer query parameter.
pub fn int(q: &HashMap<String, String>, name: &str) -> Result<Option<i64>, ApiError> {
    q.get(name)
        .map(|v| {
            v.parse()
                .map_err(|_| ApiError::invalid(name, "not an integer"))
        })
        .transpose()
}

/// A required integer query parameter.
pub fn required(q: &HashMap<String, String>, name: &str) -> Result<i64, ApiError> {
    int(q, name)?.ok_or_else(|| ApiError::invalid(name, "required"))
}

pub async fn list(
    State(s): State<AppState>,
    _o: Owner,
    Query(q): Params,
) -> Result<Json<Vec<EventRow>>, ApiError> {
    let shop = required(&q, "shop_id")?;
    let machine = int(&q, "machine_id")?;
    let device = int(&q, "device_id")?;
    let from = int(&q, "from_ms")?;
    let to = int(&q, "to_ms")?;
    let before = int(&q, "before_id")?;
    let limit = int(&q, "limit")?.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(ApiError::invalid(
            "limit",
            format!("must be 1 to {MAX_LIMIT}"),
        ));
    }
    let kind = q
        .get("kind")
        .map(|k| EventKind::parse(k).ok_or_else(|| ApiError::invalid("kind", "unknown kind")))
        .transpose()?;
    let cause = q
        .get("cause")
        .map(|c| GapCause::parse(c).ok_or_else(|| ApiError::invalid("cause", "unknown cause")))
        .transpose()?;
    super::shops::require(&s, ShopId(shop)).await?;

    let mut b: QueryBuilder<Sqlite> = QueryBuilder::new("SELECT * FROM events WHERE shop_id = ");
    b.push_bind(shop);
    if let Some(m) = machine {
        b.push(" AND machine_id = ").push_bind(m);
    }
    if let Some(d) = device {
        b.push(" AND device_id = ").push_bind(d);
    }
    if let Some(k) = kind {
        b.push(" AND kind = ").push_bind(k.as_str());
    }
    if let Some(c) = cause {
        b.push(" AND cause = ").push_bind(c.as_str());
    }
    // Events that overlap [from, to).
    if let Some(from) = from {
        b.push(" AND (ended_ms IS NULL OR ended_ms >= ")
            .push_bind(from)
            .push(")");
    }
    if let Some(to) = to {
        b.push(" AND started_ms < ").push_bind(to);
    }
    if let Some(id) = before {
        b.push(" AND (started_ms, id) < (SELECT started_ms, id FROM events WHERE id = ")
            .push_bind(id)
            .push(")");
    }
    b.push(" ORDER BY started_ms DESC, id DESC LIMIT ")
        .push_bind(limit);
    let rows = b
        .build_query_as::<EventRow>()
        .fetch_all(s.store.reader())
        .await?;
    Ok(Json(rows))
}
