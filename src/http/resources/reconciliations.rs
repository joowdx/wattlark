//! A reconciliation shaped for the `Reconciliation/*` pages (004 contracts/ui-props.md). Every
//! word comes from `labels`, so React never words a verdict itself.

use std::collections::BTreeMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::labels;
use crate::actions::reconciliations::{
    Cause, Inputs, MachineIn, MachineRow, Reconciliation, ShiftIn, Stretch, Verdict,
};
use crate::models::User;

/// The period a page is about, with the words for "the time the meter could not see".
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
    pub owed: i64,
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
    pub hint_label: Option<&'static str>,
    pub stretches: Vec<StretchResource>,
    pub href: String,
}

impl RowResource {
    pub fn new(row: &MachineRow, period: &PeriodResource) -> Self {
        Self::over(row, period, period.scope())
    }

    /// What no shift owns in the period (011 R5).
    pub fn no_shift(row: &MachineRow, period: &PeriodResource) -> Self {
        Self::over(row, period, "the time with no shift open")
    }

    fn over(row: &MachineRow, period: &PeriodResource, time: &str) -> Self {
        let no_meter = row.stretches.iter().any(|s| s.cause == Cause::NoMeter);
        Self {
            machine: row.machine.clone(),
            sold: row.sold,
            voided: row.voided,
            voided_after_close: row.voided_after_close,
            pending: row.pending,
            owed: row.owed,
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
            verdict_label: labels::verdict(row.verdict, row.by, row.unknown_ms, time),
            causes_label: labels::verdict_causes(row.verdict, no_meter),
            hint_label: row.maybe_unmarked.then_some(labels::MAYBE_UNMARKED),
            stretches: row.stretches.iter().map(StretchResource::from).collect(),
            href: format!(
                "/machines/{}/reconciliation{}",
                row.machine.id,
                period.query()
            ),
        }
    }
}

/// A shift counted together with the page's own (013 research R13).
#[derive(Clone, Debug, Serialize)]
pub struct TogetherResource {
    pub id: Uuid,
    pub attendant: String,
    pub opened_ms: i64,
    pub closed_ms: Option<i64>,
}

impl TogetherResource {
    pub async fn many(r: &Reconciliation, inputs: &Inputs) -> laravel::Result<Vec<Self>> {
        let shifts: Vec<&ShiftIn> = inputs
            .shifts
            .iter()
            .filter(|s| r.together.contains(&s.id))
            .collect();
        let openers: Vec<Uuid> = shifts.iter().map(|s| s.opened_by).collect();
        let names = User::names(openers).await?;
        Ok(shifts
            .into_iter()
            .map(|s| Self {
                id: s.id,
                attendant: names.get(&s.opened_by).cloned().unwrap_or_default(),
                opened_ms: s.opened_ms,
                closed_ms: s.closed_ms,
            })
            .collect())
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

impl AttendantOption {
    pub fn many(people: &[User]) -> Vec<Self> {
        let option = |u: &User| Self {
            id: u.id,
            username: u.username.clone(),
        };
        people.iter().map(option).collect()
    }
}

/// The props of `Reconciliation/Index`.
#[derive(Clone, Debug, Serialize)]
pub struct ReconciliationPage {
    pub period: PeriodResource,
    pub attendants: Vec<AttendantOption>,
    pub rows: Vec<RowResource>,
    pub shop_stretches: Vec<StretchResource>,
    pub no_shift: Vec<RowResource>,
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
            no_shift: r
                .no_shift
                .iter()
                .map(|row| RowResource::no_shift(row, &period))
                .collect(),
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
