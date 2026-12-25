//! What the machines did: cycles and unrecognised activity.

use laravel::str::Uuid;

use crate::actions::reconciliations::{CycleIn, SpanIn};
use crate::models::{Cycle, UnrecognisedActivity};

pub async fn cycles(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<CycleIn>> {
    let rows = Cycle::query()
        .filter(Cycle::shop_id.eq(shop))
        .filter(Cycle::started_ms.ge(from_ms))
        .filter(Cycle::started_ms.lt(to_ms))
        .order_by(Cycle::started_ms)
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|c| CycleIn {
            machine_id: c.machine_id,
            channel_id: c.channel_id,
            started_ms: c.started_ms,
            ended_ms: c.ended_ms,
            status: c.status,
            incomplete_reason: c.incomplete_reason,
            spans_gap: c.spans_gap,
            boundary_uncertain: c.boundary_uncertain,
            profile_not_validated: c.profile_not_validated,
        })
        .collect())
}

pub async fn unrecognised(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<SpanIn>> {
    let rows = UnrecognisedActivity::query()
        .filter(UnrecognisedActivity::shop_id.eq(shop))
        .filter(UnrecognisedActivity::started_ms.ge(from_ms))
        .filter(UnrecognisedActivity::started_ms.lt(to_ms))
        .order_by(UnrecognisedActivity::started_ms)
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|u| SpanIn {
            machine_id: u.machine_id,
            started_ms: u.started_ms,
            ended_ms: u.ended_ms,
        })
        .collect())
}
