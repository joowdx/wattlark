//! Putting a period's rows together: choose the shifts, attribute, count, decide, total.

use super::attribution::{Attributed, attribute};
use super::scope::Scope;
use super::{Inputs, MachineRow, NoShift, Period, Reconciliation, Totals, Verdict};

pub fn reconcile(inputs: &Inputs, period: &Period, grace_ms: i64, now_ms: i64) -> Reconciliation {
    let scope = Scope::new(inputs, period, grace_ms, now_ms);
    let open = scope.shifts.iter().any(|s| s.closed_ms.is_none())
        || matches!(*period, Period::Days { to_ms, .. } if to_ms.is_none_or(|t| t > now_ms));
    let mut rows: Vec<MachineRow> = inputs
        .machines
        .iter()
        .map(|m| scope.row(m))
        .filter(|r| r.machine.active || seen(r))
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
        shop_stretches: scope.shop_stretches,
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

/// Something sold, voided, counted or noticed: a retired machine is listed only then.
fn seen(row: &MachineRow) -> bool {
    row.sold + row.voided + row.counted > 0 || !row.unrecognised_ms.is_empty()
}

/// Nothing seen and nothing to say: an empty period shows no rows at all.
fn is_blank(row: &MachineRow) -> bool {
    !seen(row) && row.verdict == Verdict::Matches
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
