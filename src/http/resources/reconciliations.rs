//! A reconciliation shaped for the `Reconciliation/*` pages (004 contracts/ui-props.md). Every
//! word comes from `labels`, so React never words a verdict itself.

use std::collections::BTreeMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::labels;
use crate::actions::reconciliations::{
    Cause, MachineIn, MachineRow, NoShift, Reconciliation, Stretch, Verdict,
};

/// The period a page is about, with the words for "the time the plug could not see".
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PeriodResource {
    Shift {
        shift_id: Uuid,
        attendant: String,
        opened_ms: i64,
        closed_ms: Option<i64>,
    },
    Days {
        from: Option<String>,
        to: Option<String>,
        attendant: Option<String>,
    },
}

impl PeriodResource {
    fn scope(&self) -> &'static str {
        match self {
            Self::Shift { .. } => "this shift",
            Self::Days { .. } => "these days",
        }
    }

    /// The query a machine page keeps the same period with.
    fn query(&self) -> String {
        match self {
            Self::Shift { shift_id, .. } => format!("?shift={shift_id}"),
            Self::Days { from, to, .. } => {
                let part = |k: &str, v: &Option<String>| v.as_ref().map(|v| format!("{k}={v}"));
                let parts: Vec<_> = [part("from", from), part("to", to)]
                    .into_iter()
                    .flatten()
                    .collect();
                if parts.is_empty() {
                    String::new()
                } else {
                    format!("?{}", parts.join("&"))
                }
            }
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct StretchResource {
    pub from_ms: i64,
    pub to_ms: i64,
    pub open: bool,
    pub cause: Cause,
    pub cause_label: &'static str,
    pub shop_wide: bool,
}

impl From<&Stretch> for StretchResource {
    fn from(s: &Stretch) -> Self {
        Self {
            from_ms: s.from_ms,
            to_ms: s.to_ms,
            open: s.open,
            cause: s.cause,
            cause_label: labels::stretch_cause(s.cause),
            shop_wide: s.shop_wide,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RowResource {
    pub machine: MachineIn,
    pub sold: i64,
    pub voided: i64,
    pub voided_after_close: bool,
    pub pending: i64,
    pub counted: i64,
    pub counted_low: i64,
    pub at_least: bool,
    pub counted_label: String,
    pub uncertain_cycles: i64,
    pub in_grace: i64,
    pub unrecognised: usize,
    pub unrecognised_ms: Vec<i64>,
    pub verdict: Verdict,
    pub by: Option<i64>,
    pub verdict_label: String,
    pub causes_label: Option<String>,
    pub stretches: Vec<StretchResource>,
    pub href: String,
}

impl RowResource {
    pub fn new(row: &MachineRow, period: &PeriodResource) -> Self {
        let no_plug = row.stretches.iter().any(|s| s.cause == Cause::NoPlug);
        Self {
            machine: row.machine.clone(),
            sold: row.sold,
            voided: row.voided,
            voided_after_close: row.voided_after_close,
            pending: row.pending,
            counted: row.counted,
            counted_low: row.counted_low,
            at_least: row.at_least,
            counted_label: labels::counted(row.counted, row.counted_low, row.at_least),
            uncertain_cycles: row.uncertain_cycles,
            in_grace: row.in_grace,
            unrecognised: row.unrecognised_ms.len(),
            unrecognised_ms: row.unrecognised_ms.clone(),
            verdict: row.verdict,
            by: row.by,
            verdict_label: labels::verdict(row.verdict, row.by, row.unknown_ms, period.scope()),
            causes_label: labels::verdict_causes(row.verdict, no_plug),
            stretches: row.stretches.iter().map(StretchResource::from).collect(),
            href: format!(
                "/machines/{}/reconciliation{}",
                row.machine.id,
                period.query()
            ),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct NoShiftResource {
    pub machine_id: Uuid,
    pub name: String,
    pub count: usize,
    pub times_ms: Vec<i64>,
}

impl From<&NoShift> for NoShiftResource {
    fn from(n: &NoShift) -> Self {
        Self {
            machine_id: n.machine_id,
            name: n.name.clone(),
            count: n.times_ms.len(),
            times_ms: n.times_ms.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct TotalsResource {
    pub sold: i64,
    pub counted: i64,
    pub at_least: bool,
    pub by_verdict: BTreeMap<Verdict, i64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AttendantOption {
    pub id: Uuid,
    pub username: String,
}

/// The props of `Reconciliation/Index`.
#[derive(Clone, Debug, Serialize)]
pub struct ReconciliationPage {
    pub period: PeriodResource,
    pub attendants: Vec<AttendantOption>,
    pub rows: Vec<RowResource>,
    pub shop_stretches: Vec<StretchResource>,
    pub no_shift: Vec<NoShiftResource>,
    pub totals: TotalsResource,
    pub open: bool,
}

impl ReconciliationPage {
    pub fn new(
        r: &Reconciliation,
        period: PeriodResource,
        attendants: Vec<AttendantOption>,
    ) -> Self {
        Self {
            rows: r
                .rows
                .iter()
                .map(|row| RowResource::new(row, &period))
                .collect(),
            shop_stretches: r.shop_stretches.iter().map(StretchResource::from).collect(),
            no_shift: r.no_shift.iter().map(NoShiftResource::from).collect(),
            totals: TotalsResource {
                sold: r.totals.sold,
                counted: r.totals.counted,
                at_least: r.totals.at_least,
                by_verdict: r.totals.by_verdict.clone(),
            },
            open: r.open,
            period,
            attendants,
        }
    }
}
