//! Reads every stored row a reconciliation needs, in a fixed number of queries (004 R10).

use laravel::db;
use laravel::str::Uuid;

use crate::actions::reconciliations::{
    AssignmentIn, CycleIn, EventIn, Inputs, LineIn, MachineIn, Period, ShiftIn, SpanIn,
};
use crate::models::{
    ApplianceProfile, Assignment, Cycle, Event, Machine, Sale, SaleLine, Shift,
    UnrecognisedActivity, VoidHistory,
};

pub struct ReconciliationInputs;

impl ReconciliationInputs {
    /// The rows of `shop` for `period`: its shifts with the ones just before and after, their
    /// machine sale lines, and what the plugs witnessed from the first opening to the last
    /// close plus `grace_ms` (or `now_ms` while open).
    pub async fn load(
        shop: Uuid,
        period: &Period,
        grace_ms: i64,
        now_ms: i64,
    ) -> laravel::Result<Inputs> {
        let chosen = chosen(shop, period).await?;
        let ends = chosen
            .iter()
            .map(|s| s.closed_ms.map_or(now_ms, |c| c + grace_ms));
        // Days read every cycle of the days, for the ones counted with no shift open (R4).
        let (start, end_ms) = match *period {
            Period::Shift(_) => (
                chosen.first().map(|s| s.opened_ms),
                ends.max().unwrap_or(now_ms),
            ),
            Period::Days { from_ms, to_ms, .. } => (
                Some(from_ms.unwrap_or(0)),
                ends.chain([to_ms.unwrap_or(now_ms)])
                    .max()
                    .unwrap_or(now_ms),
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
            lines: lines(&sale_shifts).await?,
            cycles: cycles(shop, start_ms, end_ms).await?,
            unrecognised: unrecognised(shop, start_ms, end_ms).await?,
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

async fn lines(shifts: &[Uuid]) -> laravel::Result<Vec<LineIn>> {
    let sales = Sale::query()
        .filter(Sale::shift_id.is_in(shifts.iter().copied()))
        .get()
        .await?;
    let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
    let voids = VoidHistory::of(&ids).await?;
    let none = VoidHistory::default();
    let lines = SaleLine::query()
        .filter(SaleLine::sale_id.is_in(ids.iter().copied()))
        .filter(SaleLine::machine_id.is_not_null())
        .get()
        .await?;
    Ok(lines
        .into_iter()
        .filter_map(|l| {
            let sale = sales.iter().find(|s| s.id == l.sale_id)?;
            let history = voids.get(&sale.id).unwrap_or(&none);
            Some(LineIn {
                sale_id: sale.id,
                shift_id: sale.shift_id,
                machine_id: l.machine_id?,
                quantity: l.quantity,
                ts_ms: sale.ts_ms,
                recorded_by: sale.recorded_by,
                item_name: l.item_name,
                state: history.state(),
                approved_ms: history.approved_ms(),
            })
        })
        .collect())
}

async fn cycles(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<CycleIn>> {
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
            device_id: c.device_id,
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

async fn unrecognised(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<SpanIn>> {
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
