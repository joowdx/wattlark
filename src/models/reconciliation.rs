//! Reads every stored row a reconciliation needs, in a fixed number of queries (004 R10).

mod activity;
mod queue;

use laravel::db;
use laravel::str::Uuid;

use crate::actions::reconciliations::{EventIn, FittingIn, Inputs, MachineIn, Period, ShiftIn};
use crate::models::{ApplianceProfile, Event, Machine, Shift};
use crate::services::shift_places;

pub struct ReconciliationInputs;

impl ReconciliationInputs {
    /// The rows of `shop` for `period`: its shifts with those open at the same time and those
    /// beside them, the runs put in a machine in that time, and what the meters witnessed from the
    /// first opening to the last close plus `grace_ms` (or to now while open).
    pub async fn load(
        shop: Uuid,
        period: &Period,
        grace_ms: i64,
        now_ms: i64,
    ) -> laravel::Result<Inputs> {
        let chosen = with_overlapping(chosen(shop, period).await?).await?;
        let first = chosen.iter().map(|s| s.opened_ms).min();
        // Every end is left out of what is read, so "to now" ends just after it.
        let after_now = now_ms + 1;
        let last = chosen
            .iter()
            .map(|s| s.closed_ms.map_or(after_now, |c| c + grace_ms + 1))
            .max();
        // Days read every run and cycle of the days, for the ones no shift owns (011 R5).
        let (start_ms, end_ms) = match *period {
            Period::Shift(_) => (first.unwrap_or(0), last.unwrap_or(after_now)),
            Period::Days { from_ms, to_ms, .. } => {
                let (from, to) = (from_ms.unwrap_or(0), to_ms.unwrap_or(after_now));
                (first.unwrap_or(from).min(from), last.unwrap_or(to).max(to))
            }
        };
        let shifts = touching(shop, start_ms - grace_ms, end_ms).await?;
        let mut inputs = Inputs {
            cycles: activity::cycles(shop, start_ms, end_ms).await?,
            unrecognised: activity::unrecognised(shop, start_ms, end_ms).await?,
            events: events(shop, start_ms, end_ms).await?,
            assignments: assignments(shop, start_ms, end_ms).await?,
            machines: machines(shop).await?,
            shifts: shifts.iter().map(shift_in).collect(),
            ..Inputs::default()
        };
        queue::read(&mut inputs, shop, start_ms, end_ms).await?;
        Ok(inputs)
    }
}

async fn chosen(shop: Uuid, period: &Period) -> laravel::Result<Vec<Shift>> {
    match *period {
        Period::Shift(id) => Ok(Shift::query()
            .filter(Shift::id.eq(id))
            .filter(Shift::shop_id.eq(shop))
            .get()
            .await?),
        Period::Days { from_ms, to_ms, .. } => {
            db::query!(
                "SELECT * FROM shifts WHERE shop_id = {shop}
                   AND ({from_ms} IS NULL OR opened_ms >= {from_ms})
                   AND ({to_ms} IS NULL OR opened_ms < {to_ms})
                 ORDER BY opened_ms"
            )
            .select_as()
            .await
        }
    }
}

/// `shifts` with every one that was open at the same time as one of them, or as one of those.
async fn with_overlapping(mut shifts: Vec<Shift>) -> laravel::Result<Vec<Shift>> {
    let mut new = shifts.clone();
    while !new.is_empty() {
        let mut found: Vec<Shift> = Vec::new();
        for other in shift_places::overlaps(&new).await?.into_values().flatten() {
            if shifts.iter().chain(&found).all(|s| s.id != other.id) {
                found.push(other);
            }
        }
        shifts.extend(found.iter().cloned());
        new = found;
    }
    Ok(shifts)
}

/// The shifts open at any time from `from_ms` to `to_ms`, first opened first.
async fn touching(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<Shift>> {
    Shift::query()
        .filter(Shift::shop_id.eq(shop))
        .filter(Shift::opened_ms.lt(to_ms))
        .filter(Shift::closed_ms.is_null() | Shift::closed_ms.ge(from_ms))
        .order_by(Shift::opened_ms)
        .order_by(Shift::id)
        .get()
        .await
}

fn shift_in(s: &Shift) -> ShiftIn {
    ShiftIn {
        id: s.id,
        opened_by: s.opened_by,
        opened_ms: s.opened_ms,
        closed_ms: s.closed_ms,
    }
}

/// Gaps and relay-off overlapping the window, open ones included, and every disable and
/// enable before its end, so a meter disabled long ago still reads as disabled.
async fn events(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<EventIn>> {
    let rows: Vec<Event> = db::query!(
        "SELECT * FROM events WHERE shop_id = {shop} AND meter_id IS NOT NULL
           AND started_ms < {to_ms}
           AND ((kind IN ('gap', 'relay_off') AND (ended_ms IS NULL OR ended_ms > {from_ms}))
                OR kind IN ('meter_disabled', 'meter_enabled'))
         ORDER BY started_ms, id"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|e| {
            Some(EventIn {
                meter_id: e.meter_id?,
                channel_id: e.channel_id,
                kind: e.kind,
                cause: e.cause,
                started_ms: e.started_ms,
                ended_ms: e.ended_ms,
            })
        })
        .collect())
}

async fn assignments(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<FittingIn>> {
    let rows: Vec<(Uuid, Uuid, Uuid, i64, Option<i64>)> = db::query!(
        "SELECT m.machine_id, c.meter_id, m.channel_id, m.from_ms, m.to_ms
         FROM machine_channels m JOIN meter_channels c ON c.id = m.channel_id
         WHERE m.shop_id = {shop}
           AND m.from_ms < {to_ms} AND (m.to_ms IS NULL OR m.to_ms > {from_ms})
         ORDER BY m.from_ms"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(machine_id, meter_id, channel_id, from_ms, to_ms)| FittingIn {
                machine_id,
                meter_id,
                channel_id,
                from_ms,
                to_ms,
            },
        )
        .collect())
}

async fn machines(shop: Uuid) -> laravel::Result<Vec<MachineIn>> {
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop))
        .get()
        .await?;
    let profiles = ApplianceProfile::query()
        .filter(ApplianceProfile::id.is_in(machines.iter().map(|m| m.profile_id)))
        .get()
        .await?;
    Ok(machines
        .into_iter()
        .map(|m| MachineIn {
            validated: profiles.iter().any(|p| p.id == m.profile_id && p.validated),
            id: m.id,
            name: m.name,
            kind: m.kind,
            active: m.active,
        })
        .collect())
}
