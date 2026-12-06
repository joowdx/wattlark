//! Putting a period's rows together: choose the shifts, attribute, count, decide, total.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::attribution::{Attributed, attribute};
use super::verdict::{Facts, decide};
use super::{
    Inputs, MachineRow, NoShift, Period, Reconciliation, ShiftIn, Totals, Verdict, counts,
    stretches,
};

/// The shifts the period is about; `inputs.shifts` also holds their neighbours.
fn chosen<'a>(inputs: &'a Inputs, period: &Period) -> Vec<&'a ShiftIn> {
    inputs
        .shifts
        .iter()
        .filter(|s| match *period {
            Period::Shift(id) => s.id == id,
            Period::Days {
                from_ms,
                to_ms,
                attendant,
            } => {
                from_ms.is_none_or(|f| s.opened_ms >= f)
                    && to_ms.is_none_or(|t| s.opened_ms < t)
                    && attendant.is_none_or(|a| s.opened_by == a)
            }
        })
        .collect()
}

pub fn reconcile(inputs: &Inputs, period: &Period, grace_ms: i64, now_ms: i64) -> Reconciliation {
    let shifts = chosen(inputs, period);
    let ids: HashSet<Uuid> = shifts.iter().map(|s| s.id).collect();
    let closed: HashMap<Uuid, Option<i64>> = shifts.iter().map(|s| (s.id, s.closed_ms)).collect();
    let ours = |started_ms: i64| match attribute(started_ms, &inputs.shifts, grace_ms) {
        Attributed::Shift { id, in_grace } if ids.contains(&id) => Some(in_grace),
        _ => None,
    };
    let open = shifts.iter().any(|s| s.closed_ms.is_none())
        || matches!(*period, Period::Days { to_ms, .. } if to_ms.is_none_or(|t| t > now_ms));
    let windows = stretches::windows(shifts.iter().copied(), now_ms);
    let shop_stretches = stretches::shop(&inputs.events, &windows, now_ms);

    let mut rows: Vec<MachineRow> = inputs
        .machines
        .iter()
        .filter_map(|m| {
            let lines = inputs
                .lines
                .iter()
                .filter(|l| l.machine_id == m.id && ids.contains(&l.shift_id));
            let sold = counts::sold(lines, |l| closed.get(&l.shift_id).copied().flatten());
            let cycles = inputs
                .cycles
                .iter()
                .filter(|c| c.machine_id == m.id)
                .filter_map(|c| ours(c.started_ms).map(|g| (c, g)));
            let counted = counts::counted(cycles);
            let unrecognised_ms: Vec<i64> = inputs
                .unrecognised
                .iter()
                .filter(|u| u.machine_id == m.id && ours(u.started_ms).is_some())
                .map(|u| u.started_ms)
                .collect();
            let own =
                stretches::machine(m.id, &inputs.events, &inputs.assignments, &windows, now_ms);
            let seen = sold.sold + sold.voided + counted.counted > 0 || !unrecognised_ms.is_empty();
            if !(m.active || seen) {
                return None;
            }
            let unknown = !(own.is_empty() && shop_stretches.is_empty());
            let (verdict, by) = decide(&Facts {
                sold: sold.sold,
                low: counted.low,
                high: counted.counted,
                unknown,
                not_metered: stretches::not_metered(&own, &windows),
                not_validated: !m.validated || counted.not_validated,
            });
            Some(MachineRow {
                machine: m.clone(),
                sold: sold.sold,
                voided: sold.voided,
                voided_after_close: sold.voided_after_close,
                pending: sold.pending,
                counted: counted.counted,
                counted_low: counted.low,
                at_least: unknown,
                uncertain_cycles: counted.uncertain_cycles,
                in_grace: counted.in_grace,
                unrecognised_ms,
                unknown_ms: stretches::covered_ms(own.iter().chain(&shop_stretches)),
                stretches: own,
                verdict,
                by,
            })
        })
        .collect();
    if rows.iter().all(is_blank) {
        rows.clear();
    }
    rows.sort_by(|a, b| {
        (!a.verdict.is_disagreement(), &a.machine.name)
            .cmp(&(!b.verdict.is_disagreement(), &b.machine.name))
    });
    Reconciliation {
        totals: totals(&rows),
        rows,
        shop_stretches,
        no_shift: no_shift(inputs, period, grace_ms),
        open,
    }
}

/// Cycles of the days that no shift owns, per machine; none once an attendant is chosen (R4).
fn no_shift(inputs: &Inputs, period: &Period, grace_ms: i64) -> Vec<NoShift> {
    let Period::Days {
        from_ms,
        to_ms,
        attendant: None,
    } = *period
    else {
        return Vec::new();
    };
    inputs
        .machines
        .iter()
        .filter_map(|m| {
            let mut times_ms: Vec<i64> = inputs
                .cycles
                .iter()
                .filter(|c| c.machine_id == m.id)
                .map(|c| c.started_ms)
                .filter(|&t| from_ms.is_none_or(|f| t >= f) && to_ms.is_none_or(|e| t < e))
                .filter(|&t| attribute(t, &inputs.shifts, grace_ms) == Attributed::NoShift)
                .collect();
            times_ms.sort_unstable();
            (!times_ms.is_empty()).then(|| NoShift {
                machine_id: m.id,
                name: m.name.clone(),
                times_ms,
            })
        })
        .collect()
}

/// Nothing sold, voided, counted or noticed: an empty period shows no rows at all.
fn is_blank(row: &MachineRow) -> bool {
    row.sold + row.voided + row.counted == 0
        && row.unrecognised_ms.is_empty()
        && row.verdict == Verdict::Matches
}

fn totals(rows: &[MachineRow]) -> Totals {
    let mut by_verdict: std::collections::BTreeMap<Verdict, i64> =
        Verdict::ALL.iter().map(|v| (*v, 0)).collect();
    for row in rows {
        *by_verdict.entry(row.verdict).or_default() += 1;
    }
    Totals {
        sold: rows.iter().map(|r| r.sold).sum(),
        counted: rows.iter().map(|r| r.counted).sum(),
        at_least: rows.iter().any(|r| r.at_least),
        by_verdict,
    }
}
