//! Reads every stored row a reconciliation needs, in a fixed number of queries (004 R10).

mod activity;

use laravel::db;
use laravel::str::Uuid;

use crate::actions::reconciliations::{AssignmentIn, EventIn, Inputs, MachineIn, Period, ShiftIn};
use crate::models::{ApplianceProfile, Assignment, Event, Machine, Shift};

pub struct ReconciliationInputs;

impl ReconciliationInputs {
    /// The rows of `shop` for `period`: its shifts with the ones just before and after, their
    /// machine sale lines and those sold with no shift in the same time, and what the plugs
    /// witnessed from the first opening to the last close plus `grace_ms` (or to now while open).
    pub async fn load(
        shop: Uuid,
        period: &Period,
        grace_ms: i64,
        now_ms: i64,
    ) -> laravel::Result<Inputs> {
        let chosen = chosen(shop, period).await?;
        // Every end is left out of what is read, so "to now" ends just after it.
        let after_now = now_ms + 1;
        let ends = chosen
            .iter()
            .map(|s| s.closed_ms.map_or(after_now, |c| c + grace_ms + 1));
        // Days read every sale and cycle of the days, for the ones no shift owns (011 R5).
        let (start, end_ms) = match *period {
            Period::Shift(_) => (
                chosen.first().map(|s| s.opened_ms),
                ends.max().unwrap_or(after_now),
            ),
            Period::Days { from_ms, to_ms, .. } => (
                Some(from_ms.unwrap_or(0)),
                ends.chain([to_ms.unwrap_or(after_now)])
                    .max()
                    .unwrap_or(after_now),
            ),
        };
        let start_ms = start.unwrap_or(0);

        let mut shifts = chosen;
        if let Some(before) = neighbour(shop, start, true).await? {
            shifts.insert(0, before);
        }
        let after_ms = match *period {
            Period::Shift(_) => shifts.last().map(|s| s.opened_ms + 1),
            Period::Days { to_ms, .. } => to_ms,
        };
        if let Some(after) = neighbour(shop, after_ms, false).await? {
            shifts.push(after);
        }
        let in_period = |s: &&Shift| match *period {
            Period::Shift(id) => s.id == id,
            Period::Days { .. } => true,
        };
        let sale_shifts: Vec<Uuid> = shifts.iter().filter(in_period).map(|s| s.id).collect();
        Ok(Inputs {
            lines: activity::lines(shop, &sale_shifts, start_ms, end_ms).await?,
            cycles: activity::cycles(shop, start_ms, end_ms).await?,
            unrecognised: activity::unrecognised(shop, start_ms, end_ms).await?,
            events: events(shop, start_ms, end_ms).await?,
            assignments: assignments(shop, start_ms, end_ms).await?,
            machines: machines(shop).await?,
            shifts: shifts.iter().map(shift_in).collect(),
        })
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

/// The shift opened last before `at_ms`, or first from `at_ms` on.
async fn neighbour(shop: Uuid, at_ms: Option<i64>, before: bool) -> laravel::Result<Option<Shift>> {
    let Some(at) = at_ms else { return Ok(None) };
    let query = Shift::query().filter(Shift::shop_id.eq(shop));
    if before {
        query
            .filter(Shift::opened_ms.lt(at))
            .order_by(Shift::opened_ms.desc())
            .first()
            .await
    } else {
        query
            .filter(Shift::opened_ms.ge(at))
            .order_by(Shift::opened_ms.asc())
            .first()
            .await
    }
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
/// enable before its end, so a plug disabled long ago still reads as disabled.
async fn events(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<EventIn>> {
    let rows: Vec<Event> = db::query!(
        "SELECT * FROM events WHERE shop_id = {shop} AND device_id IS NOT NULL
           AND started_ms < {to_ms}
           AND ((kind IN ('gap', 'relay_off') AND (ended_ms IS NULL OR ended_ms > {from_ms}))
                OR kind IN ('device_disabled', 'device_enabled'))
         ORDER BY started_ms, id"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|e| {
            Some(EventIn {
                device_id: e.device_id?,
                kind: e.kind,
                cause: e.cause,
                started_ms: e.started_ms,
                ended_ms: e.ended_ms,
            })
        })
        .collect())
}

async fn assignments(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<AssignmentIn>> {
    let rows: Vec<Assignment> = db::query!(
        "SELECT * FROM machine_devices WHERE shop_id = {shop}
           AND from_ms < {to_ms} AND (to_ms IS NULL OR to_ms > {from_ms})
         ORDER BY from_ms"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .map(|a| AssignmentIn {
            machine_id: a.machine_id,
            device_id: a.device_id,
            from_ms: a.from_ms,
            to_ms: a.to_ms,
        })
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
