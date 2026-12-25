//! 004 SC-001 and SC-002 over generated shops: the core's rows against a naive count written
//! here from the spec (R3 attribution, R5 stretches, R6 ranges, R7 verdicts), never from the core.

use app::actions::reconciliations::{
    CycleIn, EventIn, FittingIn, Inputs, MachineIn, MachineRow, Period, RunIn, ShiftIn, Verdict,
    reconcile,
};
use app::models::{CycleStatus, EventKind, GapCause, IncompleteReason, MachineKind, SaleState};
use laravel::str::{Uuid, uuid7};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

const MIN: i64 = 60_000;
const GRACE: i64 = 15 * MIN;
const CAUSES: [GapCause; 7] = [
    GapCause::ServerStopped,
    GapCause::ServerOffline,
    GapCause::RouterUnreachable,
    GapCause::MeterUnreachable,
    GapCause::MeterError,
    GapCause::AuthFailed,
    GapCause::MeterRestarted,
];
const STATES: [SaleState; 4] = [
    SaleState::Recorded,
    SaleState::VoidPending,
    SaleState::Voided,
    SaleState::VoidRejected,
];

struct Shop {
    inputs: Inputs,
    now: i64,
}

fn pick<T: Copy>(rng: &mut StdRng, from: &[T]) -> T {
    *one(rng, from)
}

fn one<'a, T>(rng: &mut StdRng, from: &'a [T]) -> &'a T {
    &from[rng.random_range(0..from.len())]
}

fn generate(seed: u64, gaps: usize) -> Shop {
    let rng = &mut StdRng::seed_from_u64(seed);
    let mut shifts = Vec::new();
    let mut t = rng.random_range(0..60) * MIN;
    let n = rng.random_range(2..=4);
    for i in 0..n {
        let len = rng.random_range(120..480) * MIN;
        let open_last = i == n - 1 && rng.random_bool(0.3);
        shifts.push(ShiftIn {
            id: uuid7(),
            opened_by: uuid7(),
            opened_ms: t,
            closed_ms: (!open_last).then_some(t + len),
        });
        t += len + rng.random_range(0..40) * MIN;
    }
    let now = t + 30 * MIN;
    // Four channels: two of one meter, and two meters of one each.
    let double = uuid7();
    let channels = [double, double, uuid7(), uuid7()].map(|meter| (meter, uuid7()));
    let machines: Vec<MachineIn> = (0..3)
        .map(|i| MachineIn {
            id: uuid7(),
            name: format!("Machine {i}"),
            kind: MachineKind::Washer,
            active: true,
            validated: rng.random_bool(0.85),
        })
        .collect();

    let mut assignments = Vec::new();
    for m in &machines {
        if rng.random_bool(0.1) {
            continue;
        }
        let (meter_id, channel_id) = pick(rng, &channels);
        if rng.random_bool(0.3) {
            let next = pick(rng, &channels);
            let moved = rng.random_range(1..now / MIN) * MIN;
            assignments.push(FittingIn {
                machine_id: m.id,
                meter_id,
                channel_id,
                from_ms: 0,
                to_ms: Some(moved),
            });
            assignments.push(FittingIn {
                machine_id: m.id,
                meter_id: next.0,
                channel_id: next.1,
                from_ms: moved,
                to_ms: None,
            });
        } else {
            assignments.push(FittingIn {
                machine_id: m.id,
                meter_id,
                channel_id,
                from_ms: 0,
                to_ms: None,
            });
        }
    }

    let mut events = Vec::new();
    for _ in 0..rng.random_range(0..=gaps) {
        let start = rng.random_range(0..now / MIN) * MIN;
        let relay = rng.random_bool(0.15);
        let (meter_id, channel) = pick(rng, &channels);
        events.push(EventIn {
            meter_id,
            channel_id: (relay || rng.random_bool(0.2)).then_some(channel),
            kind: if relay {
                EventKind::RelayOff
            } else {
                EventKind::Gap
            },
            cause: (!relay).then(|| pick(rng, &CAUSES)),
            started_ms: start,
            ended_ms: (!rng.random_bool(0.1)).then(|| start + rng.random_range(5..90) * MIN),
        });
    }

    let mut runs = Vec::new();
    for s in &shifts {
        let end = s.closed_ms.unwrap_or(now);
        for _ in 0..rng.random_range(0..7) {
            let state = pick(rng, &STATES);
            let ts = rng.random_range(s.opened_ms / MIN..end / MIN) * MIN;
            runs.push(RunIn {
                order_id: uuid7(),
                number: 1,
                owed: false,
                machine_id: one(rng, &machines).id,
                ts_ms: ts,
                put_in_by: s.opened_by,
                item_name: "Wash".to_owned(),
                state,
                approved_ms: (state == SaleState::Voided)
                    .then(|| ts + rng.random_range(1..600) * MIN),
            });
        }
    }

    let mut cycles = Vec::new();
    for m in &machines {
        for _ in 0..rng.random_range(0..12) {
            let start = if rng.random_bool(0.3) {
                let edge = one(rng, &shifts).closed_ms.unwrap_or(now - MIN);
                (edge + rng.random_range(-5..=20) * MIN).clamp(0, now - MIN)
            } else {
                rng.random_range(0..now / MIN) * MIN
            };
            let status = pick(
                rng,
                &[
                    CycleStatus::Complete,
                    CycleStatus::Complete,
                    CycleStatus::Incomplete,
                    CycleStatus::InProgress,
                ],
            );
            cycles.push(CycleIn {
                machine_id: m.id,
                channel_id: pick(rng, &channels).1,
                started_ms: start,
                ended_ms: (status != CycleStatus::InProgress).then_some(start + 40 * MIN),
                status,
                incomplete_reason: (status == CycleStatus::Incomplete)
                    .then_some(IncompleteReason::StoppedMidway),
                spans_gap: rng.random_bool(0.1),
                boundary_uncertain: rng.random_bool(0.25),
                profile_not_validated: rng.random_bool(0.05),
            });
        }
    }
    cycles.sort_by_key(|c| c.started_ms);

    Shop {
        inputs: Inputs {
            shifts,
            runs,
            waits: Vec::new(),
            not_done: Vec::new(),
            cycles,
            unrecognised: Vec::new(),
            events,
            assignments,
            machines,
        },
        now,
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Naive {
    sold: i64,
    voided: i64,
    counted: i64,
    low: i64,
    unknown: bool,
    verdict: Verdict,
    by: Option<i64>,
}

fn overlaps(a: (i64, i64), b: (i64, i64)) -> bool {
    a.0.max(b.0) < a.1.min(b.1)
}

/// The shift a cycle starting, or a run put in, at `t` belongs to: the one open then, else one that closed at most
/// the grace window before with no shift opened since.
fn owner(t: i64, shifts: &[ShiftIn]) -> Option<Uuid> {
    if let Some(s) = shifts
        .iter()
        .find(|s| s.opened_ms <= t && s.closed_ms.is_none_or(|c| t < c))
    {
        return Some(s.id);
    }
    shifts
        .iter()
        .filter(|s| s.closed_ms.is_some_and(|c| c <= t && t - c <= GRACE))
        .find(|s| {
            let closed = s.closed_ms.unwrap();
            !shifts
                .iter()
                .any(|o| o.opened_ms > closed && o.opened_ms <= t)
        })
        .map(|s| s.id)
}

fn naive(shop: &Shop, chosen: &[&ShiftIn], m: &MachineIn) -> Naive {
    let i = &shop.inputs;
    let ours = |id: Uuid| chosen.iter().any(|s| s.id == id);
    let windows: Vec<(i64, i64)> = chosen
        .iter()
        .map(|s| (s.opened_ms, s.closed_ms.unwrap_or(shop.now)))
        .collect();

    let mut sold = 0;
    let mut voided = 0;
    for r in i
        .runs
        .iter()
        .filter(|r| r.machine_id == m.id && owner(r.ts_ms, &i.shifts).is_some_and(ours))
    {
        if r.state == SaleState::Voided {
            voided += 1;
        } else {
            sold += 1;
        }
    }

    let counted: Vec<&CycleIn> = i
        .cycles
        .iter()
        .filter(|c| c.machine_id == m.id && owner(c.started_ms, &i.shifts).is_some_and(ours))
        .collect();
    let high = counted.len() as i64;
    let mut low = high;
    let mut run = 0;
    for c in &counted {
        run = if c.boundary_uncertain { run + 1 } else { 0 };
        if run > 1 {
            low -= 1;
        }
    }

    let held: Vec<((Uuid, Uuid), (i64, i64))> = i
        .assignments
        .iter()
        .filter(|a| a.machine_id == m.id)
        .map(|a| {
            (
                (a.meter_id, a.channel_id),
                (a.from_ms, a.to_ms.unwrap_or(i64::MAX)),
            )
        })
        .collect();
    let unknown = i.events.iter().any(|e| {
        let span = (e.started_ms, e.ended_ms.unwrap_or(i64::MAX));
        let shop_wide = e.cause.is_some_and(GapCause::is_shop_wide);
        windows.iter().any(|w| {
            if shop_wide {
                overlaps(span, *w)
            } else {
                held.iter().any(|((meter, channel), h)| {
                    *meter == e.meter_id
                        && e.channel_id.is_none_or(|c| c == *channel)
                        && overlaps(span, *h)
                        && overlaps((span.0.max(h.0), span.1.min(h.1)), *w)
                })
            }
        })
    }) || held.is_empty();
    let not_metered = held.is_empty();
    let not_validated = !m.validated || counted.iter().any(|c| c.profile_not_validated);

    let (verdict, by) = if not_metered {
        (Verdict::NotMetered, None)
    } else if not_validated {
        (Verdict::NotValidated, None)
    } else if sold < low {
        (Verdict::MoreCounted, Some(low - sold))
    } else if unknown {
        (Verdict::CannotCheck, None)
    } else if sold > high {
        (Verdict::MoreSold, Some(sold - high))
    } else if low < high {
        (Verdict::Uncertain, None)
    } else {
        (Verdict::Matches, None)
    };
    Naive {
        sold,
        voided,
        counted: high,
        low,
        unknown,
        verdict,
        by,
    }
}

fn from_row(r: &MachineRow) -> Naive {
    Naive {
        sold: r.sold,
        voided: r.voided,
        counted: r.counted,
        low: r.counted_low,
        unknown: r.at_least,
        verdict: r.verdict,
        by: r.by,
    }
}

/// Every period of a shop: each shift, and all of them as one range of days.
fn periods(shop: &Shop) -> Vec<(Period, Vec<&ShiftIn>)> {
    let shifts = &shop.inputs.shifts;
    shifts
        .iter()
        .map(|s| (Period::Shift(s.id), vec![s]))
        .chain([(
            Period::Days {
                from_ms: None,
                to_ms: None,
                attendant: None,
            },
            shifts.iter().collect(),
        )])
        .collect()
}

#[test]
fn f004_sc001_counts_and_verdicts_equal_an_independent_count() {
    let mut seen = std::collections::BTreeSet::new();
    let mut in_grace = 0;
    for seed in 0..300 {
        let shop = generate(seed, 6);
        for (period, chosen) in periods(&shop) {
            let r = reconcile(&shop.inputs, &period, GRACE, shop.now);
            for m in &shop.inputs.machines {
                let want = naive(&shop, &chosen, m);
                match r.rows.iter().find(|row| row.machine.id == m.id) {
                    Some(row) => {
                        assert_eq!(from_row(row), want, "seed {seed}, {period:?}, {}", m.name);
                        seen.insert(row.verdict);
                        in_grace += row.in_grace;
                    }
                    None => assert!(
                        want.sold == 0
                            && want.voided == 0
                            && want.counted == 0
                            && want.verdict == Verdict::Matches,
                        "seed {seed}, {period:?}: {} left out but {want:?}",
                        m.name
                    ),
                }
            }
        }
    }
    assert_eq!(seen.len(), 7, "verdicts reached: {seen:?}");
    assert!(in_grace > 50, "only {in_grace} cycles in a grace window");
}

#[test]
fn f004_sc002_an_overlapping_stretch_is_never_certain() {
    let mut overlapping = 0;
    for seed in 1_000..1_300 {
        let shop = generate(seed, 12);
        for (period, chosen) in periods(&shop) {
            let r = reconcile(&shop.inputs, &period, GRACE, shop.now);
            for row in &r.rows {
                if !naive(&shop, &chosen, &row.machine).unknown {
                    continue;
                }
                overlapping += 1;
                assert!(row.at_least, "seed {seed}: {row:?}");
                assert!(
                    !matches!(row.verdict, Verdict::MoreSold | Verdict::Matches),
                    "seed {seed}: {row:?}"
                );
            }
        }
    }
    assert!(
        overlapping > 500,
        "only {overlapping} rows overlapped a stretch"
    );
}
