//! What was sold and what the machines did: the sale lines, cycles and unrecognised activity.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use crate::actions::reconciliations::{CycleIn, LineIn, SpanIn};
use crate::models::{Cycle, Sale, SaleLine, UnrecognisedActivity, VoidHistory};
use crate::services::shift_totals::{self, Placed};

/// The machine lines sold in `shifts`, and all those sold from `from_ms` to `to_ms`, each with the
/// shift it counts in; none when it was made after that shift closed.
pub async fn lines(
    shop: Uuid,
    shifts: &[Uuid],
    from_ms: i64,
    to_ms: i64,
) -> laravel::Result<Vec<LineIn>> {
    let mut sales = Sale::query()
        .filter(Sale::shop_id.eq(shop))
        .filter(Sale::ts_ms.ge(from_ms))
        .filter(Sale::ts_ms.lt(to_ms))
        .get()
        .await?;
    let seen: HashSet<Uuid> = sales.iter().map(|s| s.id).collect();
    let stored = Sale::query()
        .filter(Sale::shift_id.is_in(shifts.iter().copied()))
        .get()
        .await?;
    sales.extend(stored.into_iter().filter(|s| !seen.contains(&s.id)));
    let sales: HashMap<Uuid, Placed> = shift_totals::place(sales, &[])
        .await?
        .into_iter()
        .map(|p| (p.sale.id, p))
        .collect();
    let ids: Vec<Uuid> = sales.keys().copied().collect();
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
            let Placed {
                sale,
                after_closing,
            } = sales.get(&l.sale_id)?;
            let history = voids.get(&sale.id).unwrap_or(&none);
            Some(LineIn {
                sale_id: sale.id,
                shift_id: sale.shift_id.filter(|_| !after_closing),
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
