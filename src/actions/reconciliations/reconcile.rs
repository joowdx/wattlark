//! Putting a period's rows together: choose the shifts, attribute, count, decide, total.

use super::scope::Scope;
use super::{Inputs, MachineRow, NotDoneIn, Period, Reconciliation, Totals, Verdict};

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
    sort(&mut rows);
    let apart = Scope::no_shift(inputs, period, grace_ms, now_ms);
    let mut no_shift: Vec<MachineRow> = apart
        .iter()
        .flat_map(|scope| inputs.machines.iter().map(|m| scope.row(m)))
        .filter(seen)
        .collect();
    sort(&mut no_shift);
    let together = scope.together.clone();
    let mut not_done: Vec<NotDoneIn> = scope
        .not_done()
        .chain(apart.iter().flat_map(Scope::not_done))
        .cloned()
        .collect();
    not_done.sort_by_key(|n| n.ts_ms);
    Reconciliation {
        waiting: scope.waiting,
        not_done,
        totals: totals(rows.iter().chain(&no_shift)),
        shop_stretches: match &apart {
            Some(apart) if !no_shift.is_empty() => scope.shop_stretches_with(apart),
            _ => scope.shop_stretches,
        },
        rows,
        no_shift,
        open,
        together,
    }
}

/// Disagreements first, then as in every list of machines.
fn sort(rows: &mut [MachineRow]) {
    rows.sort_by_cached_key(|row| {
        let place = row.machine.kind.place(&row.machine.name);
        (!row.verdict.is_disagreement(), place)
    });
}

/// Something sold, voided, counted or noticed: a retired machine is listed only then.
pub fn seen(row: &MachineRow) -> bool {
    row.sold + row.voided + row.counted > 0 || !row.unrecognised_ms.is_empty()
}

/// Nothing seen and nothing to say: an empty period shows no rows at all.
fn is_blank(row: &MachineRow) -> bool {
    !seen(row) && row.verdict == Verdict::Matches
}

fn totals<'a>(rows: impl Iterator<Item = &'a MachineRow>) -> Totals {
    let mut totals = Totals {
        by_verdict: Verdict::ALL.iter().map(|v| (*v, 0)).collect(),
        ..Totals::default()
    };
    for row in rows {
        totals.sold += row.sold;
        totals.counted += row.counted;
        totals.at_least |= row.at_least;
        *totals.by_verdict.entry(row.verdict).or_default() += 1;
    }
    totals
}
