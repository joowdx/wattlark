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

mod activity;

use activity::{Activity, Cycle, Kind, Split, end, flag, open};

impl Washer {
    pub fn new(p: WasherParams) -> Self {
        Self {
            strokes: StrokeBuilder::new(&p),
            p,
            phase: None,
        }
    }

    pub fn feed(&mut self, t: Tick, out: &mut Vec<Output>) {
        let finished = self.strokes.feed(t.ts_ms, t.power_w, t.gap_from.is_some());
        if let Some(s) = finished {
            self.on_stroke(s, out);
        }
        if t.gap_from.is_none() {
            self.expire(t.ts_ms, out);
        }
        self.on_reading(&t, out);
    }

    pub fn cut(&mut self, reason: IncompleteReason, out: &mut Vec<Output>) {
        if let Some(a) = self.phase.take() {
            end(a, Some(reason), out);
        }
        self.strokes = StrokeBuilder::new(&self.p);
    }

    pub fn abandon_quiet_ms(&self) -> i64 {
        self.p.abandon_quiet_ms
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
                    c.spun = true;
                    c.tumbles = 0;
                    c.after_spin = true;
                    c.bumps = 0;
                    c.split = None;
                }
                StrokeKind::Tumble => {
                    c.tumbles += 1;
                    // A tumble among the end bumps is part of the ending, as the bumps are; one
                    // straight after the spin is the wash going on.
                    c.after_spin = c.after_spin && c.bumps > 0 && c.tumbles <= self.p.end_tumbles;
                    if !c.after_spin {
                        c.bumps = 0;
                        c.split = None;
                    }
                }
                StrokeKind::Bump => {
                    c.bumps += 1;
                    // A balancing run before a spin never rests at standby that long; a new
                    // load always does.
                    if c.spun
                        && c.bumps >= self.p.start_bumps
                        && let Some(at) = c.split
                        && at.quiet_ms >= self.p.split_quiet_ms
                    {
                        let next = self.split(at, out);
                        self.phase = Some(next);
                    }
                }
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
        if let Some((from_ms, to_ms)) = at.gap {
            out.push(Output::GapSeen {
                from_ms,
                to_ms,
                cycle: Some(next.started_ms),
            });
            flag(&mut next, CycleFlag::SpansGap, out);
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

    fn on_reading(&mut self, t: &Tick, out: &mut Vec<Output>) {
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
        if let Kind::Cycle(c) = &mut a.kind
            && let Some(s) = &mut c.split
        {
            s.tally.add(t);
            s.gap = gap.or(s.gap);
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
            && c.spun
        {
            let quiet_ms = t.ts_ms - a.last_active_ms;
            if c.split.is_none_or(|s| quiet_ms > s.quiet_ms) {
                c.split = Some(Split {
                    quiet_ms,
                    end_ms: a.last_active_ms,
                    end_tally: a.at_last_active,
                    start_ms: t.ts_ms,
                    tally: Tally::start(t),
                    at_last_active: Tally::start(t),
                    gap: None,
                });
            }
            if let Some(s) = &mut c.split {
                s.at_last_active = s.tally;
            }
        }
        a.last_active_ms = t.ts_ms;
        a.at_last_active = a.total;
    }
}
