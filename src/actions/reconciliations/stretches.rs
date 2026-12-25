//! What the meter could not see, per machine and once for the whole shop (research R5). Every
//! stretch is clipped to the period's windows, and a machine's own to each meter's assignment.

use std::collections::BTreeMap;

use laravel::str::Uuid;

use super::{Cause, EventIn, FittingIn, ShiftIn, Stretch};
use crate::models::EventKind;

/// Half-open epoch-ms time, `[from, to)`.
pub type Span = (i64, i64);

const FOREVER: i64 = i64::MAX;

/// The chosen shifts' times, merged; a shift still open runs to now.
pub fn windows<'a>(shifts: impl IntoIterator<Item = &'a ShiftIn>, now_ms: i64) -> Vec<Span> {
    merge(
        shifts
            .into_iter()
            .map(|s| (s.opened_ms, s.closed_ms.unwrap_or(now_ms)))
            .collect(),
    )
}

/// The time of `days` up to now that no shift, nor the grace window after one, covers.
pub fn no_shift(shifts: &[ShiftIn], days: Span, grace_ms: i64, now_ms: i64) -> Vec<Span> {
    let owned = shifts
        .iter()
        .map(|s| (s.opened_ms, s.closed_ms.map_or(FOREVER, |c| c + grace_ms)))
        .collect();
    let (from, to) = (days.0, days.1.min(now_ms));
    if from >= to {
        return Vec::new();
    }
    uncovered(&[(from, to)], &merge(owned))
}

/// `machine_id`'s own stretches: its meters' gaps (not shop-wide ones), relay-off and disabled
/// time, each only while that meter held the machine, and "no meter fitted" for the rest.
pub fn machine(
    machine_id: Uuid,
    events: &[EventIn],
    assignments: &[FittingIn],
    windows: &[Span],
    now_ms: i64,
) -> Vec<Stretch> {
    let mine: Vec<&FittingIn> = assignments
        .iter()
        .filter(|a| a.machine_id == machine_id)
        .collect();
    let mut out = Vec::new();
    for a in &mine {
        let held: Vec<Span> = clip((a.from_ms, a.to_ms.unwrap_or(FOREVER)), windows).collect();
        let meter: Vec<&EventIn> = events
            .iter()
            .filter(|e| e.device_id == a.device_id)
            .collect();
        for e in &meter {
            let cause = match (e.kind, e.cause) {
                (EventKind::Gap, Some(c)) if c.is_shop_wide() => continue,
                (EventKind::Gap, Some(c)) => Cause::from(c),
                (EventKind::Gap, None) => Cause::MeterUnreachable,
                (EventKind::RelayOff, _) => Cause::RelayOff,
                _ => continue,
            };
            let span = (e.started_ms, e.ended_ms.unwrap_or(FOREVER));
            let open = e.ended_ms.is_none();
            out.extend(clip(span, &held).map(|s| stretch(s, cause, open, now_ms, false)));
        }
        for (span, open) in disabled(&meter) {
            out.extend(
                clip(span, &held).map(|s| stretch(s, Cause::MeterDisabled, open, now_ms, false)),
            );
        }
    }
    let assigned = merge(
        mine.iter()
            .map(|a| (a.from_ms, a.to_ms.unwrap_or(FOREVER)))
            .collect(),
    );
    out.extend(
        uncovered(windows, &assigned)
            .into_iter()
            .map(|s| stretch(s, Cause::NoMeter, true, now_ms, false)),
    );
    out.sort_by_key(|s| (s.from_ms, s.to_ms));
    out
}

/// Gaps the server caused, merged across every meter of the shop, one list per cause.
pub fn shop(events: &[EventIn], windows: &[Span], now_ms: i64) -> Vec<Stretch> {
    let mut by_cause: BTreeMap<Cause, (Vec<Span>, bool)> = BTreeMap::new();
    for e in events {
        let Some(c) = e
            .cause
            .filter(|c| e.kind == EventKind::Gap && c.is_shop_wide())
        else {
            continue;
        };
        let entry = by_cause.entry(c.into()).or_default();
        entry
            .0
            .extend(clip((e.started_ms, e.ended_ms.unwrap_or(FOREVER)), windows));
        entry.1 |= e.ended_ms.is_none();
    }
    let mut out: Vec<Stretch> = by_cause
        .into_iter()
        .flat_map(|(cause, (spans, open))| {
            merge(spans)
                .into_iter()
                .map(move |s| stretch(s, cause, open, now_ms, true))
        })
        .collect();
    out.sort_by_key(|s| (s.from_ms, s.to_ms));
    out
}

/// The time the stretches cover, overlaps counted once.
pub fn covered_ms<'a>(stretches: impl IntoIterator<Item = &'a Stretch>) -> i64 {
    total(&merge(
        stretches
            .into_iter()
            .map(|s| (s.from_ms, s.to_ms))
            .collect(),
    ))
}

/// No meter, or a disabled one, for the whole period (research R7 row 1).
pub fn not_metered(stretches: &[Stretch], windows: &[Span]) -> bool {
    let blind = stretches
        .iter()
        .filter(|s| matches!(s.cause, Cause::NoMeter | Cause::MeterDisabled));
    let period = total(windows);
    period > 0 && covered_ms(blind) >= period
}

fn stretch(span: Span, cause: Cause, open: bool, now_ms: i64, shop_wide: bool) -> Stretch {
    Stretch {
        from_ms: span.0,
        to_ms: span.1,
        open: open && span.1 == now_ms,
        cause,
        shop_wide,
    }
}

/// From each `meter_disabled` to the next `meter_enabled`; still open when none follows.
fn disabled(meter: &[&EventIn]) -> Vec<(Span, bool)> {
    let mut toggles: Vec<&&EventIn> = meter
        .iter()
        .filter(|e| matches!(e.kind, EventKind::MeterDisabled | EventKind::MeterEnabled))
        .collect();
    toggles.sort_by_key(|e| e.started_ms);
    let (mut out, mut since) = (Vec::new(), None);
    for e in toggles {
        match (e.kind, since) {
            (EventKind::MeterDisabled, None) => since = Some(e.started_ms),
            (EventKind::MeterEnabled, Some(from)) => {
                out.push(((from, e.started_ms), false));
                since = None;
            }
            _ => {}
        }
    }
    out.extend(since.map(|from| ((from, FOREVER), true)));
    out
}

fn clip(span: Span, windows: &[Span]) -> impl Iterator<Item = Span> + '_ {
    windows.iter().filter_map(move |&(a, b)| {
        let (from, to) = (span.0.max(a), span.1.min(b));
        (from < to).then_some((from, to))
    })
}

pub fn merge(mut spans: Vec<Span>) -> Vec<Span> {
    spans.retain(|(a, b)| a < b);
    spans.sort_unstable();
    let mut out: Vec<Span> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// The parts of `windows` that `covered` (merged) leaves out.
fn uncovered(windows: &[Span], covered: &[Span]) -> Vec<Span> {
    let mut out = Vec::new();
    for &(a, b) in windows {
        let mut at = a;
        for &(from, to) in covered.iter().filter(|(f, t)| *t > a && *f < b) {
            if from > at {
                out.push((at, from));
            }
            at = at.max(to);
        }
        if at < b {
            out.push((at, b));
        }
    }
    out
}

fn total(spans: &[Span]) -> i64 {
    spans.iter().map(|(a, b)| b - a).sum()
}
