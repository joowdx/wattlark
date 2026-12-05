//! The washer grammar (research R1, R5, R6). Boundaries come from the order and count of strokes;
//! the only timed values are the profile's stroke widths and confirmation waits.

use super::strokes::{Stroke, StrokeBuilder, StrokeKind};
use super::{OpenCycle, Output, Tally, Tick};
use crate::models::{CycleFlag, IncompleteReason, WasherParams};

#[derive(Clone, Debug)]
pub(crate) struct Washer {
    p: WasherParams,
    strokes: StrokeBuilder,
    phase: Option<Activity>,
}

/// Activity since the last standby, whatever it turns out to be.
#[derive(Clone, Debug)]
struct Activity {
    started_ms: i64,
    last_active_ms: i64,
    total: Tally,
    at_last_active: Tally,
    /// Standby came right after a gap and no activity has followed.
    gap_pending: bool,
    kind: Kind,
}

#[derive(Clone, Debug)]
enum Kind {
    /// Not enough bumps yet to call it a cycle.
    Sensing {
        bumps: u32,
        /// The gap just before the first activity.
        gap_before: Option<(i64, i64)>,
        /// A gap inside the activity.
        gap_inside: Option<(i64, i64)>,
    },
    /// Activity with no washer signature.
    Unknown,
    Cycle(Cycle),
}

#[derive(Clone, Debug)]
struct Cycle {
    reason: Option<IncompleteReason>,
    spans_gap: bool,
    boundary_uncertain: bool,
    /// A spin was the last stroke other than a bump.
    after_spin: bool,
    bumps_since_spin: u32,
    /// The longest quiet since the last motor reading.
    window: Option<Split>,
    /// The longest quiet after the `settle_bumps`-th bump since the spin: where a new cycle
    /// would start.
    split: Option<Split>,
}

/// A quiet between two activity readings where one cycle could end and the next begin.
#[derive(Clone, Copy, Debug)]
struct Split {
    quiet_ms: i64,
    end_ms: i64,
    end_tally: Tally,
    start_ms: i64,
    /// From `start_ms` on, as the next cycle would count it.
    tally: Tally,
    at_last_active: Tally,
}

impl Washer {
    pub fn new(p: WasherParams) -> Self {
        Self {
            strokes: StrokeBuilder::new(&p),
            p,
            phase: None,
        }
    }

    pub fn feed(&mut self, t: Tick, out: &mut Vec<Output>) {
        let was_building = self.strokes.is_building();
        let finished = self.strokes.feed(t.ts_ms, t.power_w, t.gap_from.is_some());
        let new_stroke = t.power_w >= self.p.motor_w && (!was_building || finished.is_some());
        if let Some(s) = finished {
            self.on_stroke(s, out);
        }
        if t.gap_from.is_none() {
            self.expire(t.ts_ms, out);
        }
        self.on_reading(&t, new_stroke, out);
    }

    pub fn plug_changed(&mut self, out: &mut Vec<Output>) {
        if let Some(a) = self.phase.take() {
            end(a, Some(IncompleteReason::PlugChanged), out);
        }
        self.strokes = StrokeBuilder::new(&self.p);
    }

    pub fn open_cycle(&self) -> Option<i64> {
        match &self.phase {
            Some(a) if matches!(a.kind, Kind::Cycle(_)) => Some(a.started_ms),
            _ => None,
        }
    }

    pub fn idle(&self) -> bool {
        self.phase.is_none() && !self.strokes.is_building()
    }

    pub fn restore(&mut self, open: &OpenCycle) {
        if let Some(a) = &mut self.phase
            && a.started_ms == open.started_ms
            && let Kind::Cycle(c) = &mut a.kind
        {
            c.spans_gap |= open.spans_gap;
            c.boundary_uncertain |= open.boundary_uncertain;
        }
    }

    fn on_stroke(&mut self, s: Stroke, out: &mut Vec<Output>) {
        let Some(a) = &mut self.phase else { return };
        match &mut a.kind {
            Kind::Sensing {
                bumps,
                gap_before,
                gap_inside,
            } => match s.kind {
                StrokeKind::Bump => {
                    *bumps += 1;
                    if *bumps >= self.p.sensing_bumps {
                        // R6: activity that first shows after a gap may have started inside it.
                        let (before, inside) = (*gap_before, *gap_inside);
                        open(a, before.map(|_| IncompleteReason::StartInGap), out);
                        for (from_ms, to_ms) in before.into_iter().chain(inside) {
                            out.push(Output::GapSeen {
                                from_ms,
                                to_ms,
                                cycle: Some(a.started_ms),
                            });
                        }
                        if inside.is_some() {
                            flag(a, CycleFlag::SpansGap, out);
                        }
                    }
                }
                _ => match *gap_before {
                    Some((from_ms, to_ms)) => {
                        open(a, Some(IncompleteReason::StartInGap), out);
                        out.push(Output::GapSeen {
                            from_ms,
                            to_ms,
                            cycle: Some(a.started_ms),
                        });
                        self.on_stroke(s, out);
                    }
                    None => a.kind = Kind::Unknown,
                },
            },
            Kind::Unknown => {}
            Kind::Cycle(c) => match s.kind {
                StrokeKind::Spin => {
                    c.after_spin = true;
                    c.bumps_since_spin = 0;
                    c.split = None;
                }
                StrokeKind::Tumble => {
                    c.after_spin = false;
                    c.bumps_since_spin = 0;
                    c.split = None;
                }
                StrokeKind::Bump if c.after_spin => {
                    c.bumps_since_spin += 1;
                    if c.bumps_since_spin >= self.p.start_bumps
                        && let Some(at) = c.split
                    {
                        let next = self.split(at, out);
                        self.phase = Some(next);
                    }
                }
                StrokeKind::Bump => {}
            },
        }
    }

    /// Closes the open cycle at `at` and opens the next one after it (research R1 (b)).
    fn split(&mut self, at: Split, out: &mut Vec<Output>) -> Activity {
        let mut a = self.phase.take().expect("a cycle is open");
        let uncertain = at.quiet_ms < self.p.clear_split_ms;
        if uncertain {
            flag(&mut a, CycleFlag::BoundaryUncertain, out);
        }
        let Kind::Cycle(c) = &a.kind else {
            unreachable!("only a cycle splits")
        };
        out.push(Output::Closed {
            started_ms: a.started_ms,
            ended_ms: at.end_ms,
            reason: c.reason,
            energy_wh: at.end_tally.energy_wh,
            peak_w: at.end_tally.peak_w,
        });
        out.push(Output::Opened {
            started_ms: at.start_ms,
        });
        let mut next = Activity {
            started_ms: at.start_ms,
            last_active_ms: a.last_active_ms,
            total: at.tally,
            at_last_active: at.at_last_active,
            gap_pending: false,
            kind: Kind::Cycle(Cycle::new(None, false)),
        };
        if uncertain {
            flag(&mut next, CycleFlag::BoundaryUncertain, out);
        }
        next
    }

    /// Ends the activity once standby has lasted its confirmation wait (research R1 (a), R5).
    fn expire(&mut self, ts_ms: i64, out: &mut Vec<Output>) {
        let Some(a) = &self.phase else { return };
        let wait = match &a.kind {
            Kind::Cycle(c) if c.after_spin => self.p.close_quiet_ms,
            _ => self.p.abandon_quiet_ms,
        };
        if ts_ms - a.last_active_ms < wait {
            return;
        }
        let a = self.phase.take().expect("checked above");
        let reason = match &a.kind {
            _ if a.gap_pending => Some(IncompleteReason::EndInGap),
            Kind::Cycle(c) if c.reason.is_some() => c.reason,
            Kind::Cycle(c) if !c.after_spin => Some(IncompleteReason::StoppedMidway),
            _ => None,
        };
        end(a, reason, out);
    }

    fn on_reading(&mut self, t: &Tick, new_stroke: bool, out: &mut Vec<Output>) {
        let active = t.power_w >= self.p.standby_w;
        let gap = t.gap_from.map(|from_ms| (from_ms, t.ts_ms));
        let Some(a) = &mut self.phase else {
            if active {
                self.phase = Some(Activity {
                    started_ms: t.ts_ms,
                    last_active_ms: t.ts_ms,
                    total: Tally::start(t),
                    at_last_active: Tally::start(t),
                    gap_pending: false,
                    kind: Kind::Sensing {
                        bumps: 0,
                        gap_before: gap,
                        gap_inside: None,
                    },
                });
            }
            return;
        };
        a.total.add(t);
        if let Kind::Cycle(c) = &mut a.kind {
            for s in [&mut c.window, &mut c.split].into_iter().flatten() {
                s.tally.add(t);
            }
        }
        if let (Some(g), Kind::Sensing { gap_inside, .. }) = (gap, &mut a.kind) {
            *gap_inside = Some(g);
        }
        // R6: a cycle can only end in a gap that activity ran right up to.
        if let Some((from_ms, _)) = gap {
            a.gap_pending = !active && a.last_active_ms == from_ms;
            if active && matches!(a.kind, Kind::Cycle(_)) {
                flag(a, CycleFlag::SpansGap, out);
            }
        } else if a.gap_pending {
            a.gap_pending = !active;
            if active && matches!(a.kind, Kind::Cycle(_)) {
                flag(a, CycleFlag::SpansGap, out);
            }
        }
        if !active {
            return;
        }
        if let Kind::Cycle(c) = &mut a.kind
            && c.after_spin
        {
            let quiet_ms = t.ts_ms - a.last_active_ms;
            if c.window.is_none_or(|w| quiet_ms > w.quiet_ms) {
                c.window = Some(Split {
                    quiet_ms,
                    end_ms: a.last_active_ms,
                    end_tally: a.at_last_active,
                    start_ms: t.ts_ms,
                    tally: Tally::start(t),
                    at_last_active: Tally::start(t),
                });
            }
            if t.power_w >= self.p.motor_w {
                if new_stroke && c.bumps_since_spin == self.p.settle_bumps && c.split.is_none() {
                    c.split = c.window;
                }
                c.window = None;
            }
            for s in [&mut c.window, &mut c.split].into_iter().flatten() {
                s.at_last_active = s.tally;
            }
        }
        a.last_active_ms = t.ts_ms;
        a.at_last_active = a.total;
    }
}

impl Cycle {
    fn new(reason: Option<IncompleteReason>, spans_gap: bool) -> Self {
        Self {
            reason,
            spans_gap,
            boundary_uncertain: false,
            after_spin: false,
            bumps_since_spin: 0,
            window: None,
            split: None,
        }
    }
}

fn open(a: &mut Activity, reason: Option<IncompleteReason>, out: &mut Vec<Output>) {
    out.push(Output::Opened {
        started_ms: a.started_ms,
    });
    a.kind = Kind::Cycle(Cycle::new(reason, false));
}

/// Flags the open cycle once.
fn flag(a: &mut Activity, flag: CycleFlag, out: &mut Vec<Output>) {
    let Kind::Cycle(c) = &mut a.kind else { return };
    let set = match flag {
        CycleFlag::SpansGap => &mut c.spans_gap,
        CycleFlag::BoundaryUncertain => &mut c.boundary_uncertain,
    };
    if !*set {
        *set = true;
        out.push(Output::Flagged {
            started_ms: a.started_ms,
            flag,
        });
    }
}

/// Records the end of an activity at its last active reading.
fn end(a: Activity, reason: Option<IncompleteReason>, out: &mut Vec<Output>) {
    let (energy_wh, peak_w) = (a.at_last_active.energy_wh, a.at_last_active.peak_w);
    out.push(match a.kind {
        Kind::Cycle(_) => Output::Closed {
            started_ms: a.started_ms,
            ended_ms: a.last_active_ms,
            reason,
            energy_wh,
            peak_w,
        },
        _ => Output::Unrecognised {
            started_ms: a.started_ms,
            ended_ms: a.last_active_ms,
            energy_wh,
            peak_w,
        },
    });
}
