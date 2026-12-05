//! The dryer grammar (research R3, R6): one cycle per motor run, from the first reading at run
//! power to the last, whatever the heat or length. Only the off confirmation is timed. Power
//! below run power outside a run is no dryer state and is not tracked.

use super::{OpenCycle, Output, Tally, Tick};
use crate::models::{CycleFlag, DryerParams, IncompleteReason};

#[derive(Clone, Debug)]
pub(crate) struct Dryer {
    p: DryerParams,
    phase: Phase,
}

#[derive(Clone, Debug)]
enum Phase {
    Idle,
    Run(Run),
}

#[derive(Clone, Debug)]
struct Run {
    started_ms: i64,
    highs: u32,
    last_high_ms: i64,
    total: Tally,
    at_last_high: Tally,
    /// The first of the readings below `off_w` that follow the last high one.
    below_since: Option<i64>,
    /// The run's first reading came right after a gap.
    gap_before: Option<(i64, i64)>,
    /// A gap inside the run, seen before it opened.
    gap_inside: Option<(i64, i64)>,
    /// The run was going into a gap and power was off after it.
    end_in_gap: bool,
    spans_gap: bool,
    boundary_uncertain: bool,
}

impl Dryer {
    pub fn new(p: DryerParams) -> Self {
        Self {
            p,
            phase: Phase::Idle,
        }
    }

    pub fn feed(&mut self, t: Tick, out: &mut Vec<Output>) {
        let high = t.power_w >= self.p.run_w;
        let active = t.power_w >= self.p.off_w;
        match &mut self.phase {
            Phase::Idle => {
                if high {
                    self.start_run(&t, out);
                }
            }
            Phase::Run(r) => {
                r.total.add(&t);
                if let Some(from_ms) = t.gap_from {
                    let running = r.below_since.is_none();
                    r.below_since = None;
                    if active {
                        r.spans(from_ms, t.ts_ms, self.p.run_min_readings, out);
                    } else {
                        r.end_in_gap = running;
                    }
                }
                if high {
                    r.highs += 1;
                    r.last_high_ms = t.ts_ms;
                    r.at_last_high = r.total;
                    r.below_since = None;
                    r.end_in_gap = false;
                    if r.highs == self.p.run_min_readings {
                        r.open(out);
                    }
                } else if !active {
                    let since = *r.below_since.get_or_insert(t.ts_ms);
                    if t.ts_ms - since >= self.p.off_confirm_ms {
                        let Phase::Run(r) = std::mem::replace(&mut self.phase, Phase::Idle) else {
                            unreachable!()
                        };
                        self.end(r, None, out);
                    }
                } else {
                    r.below_since = None;
                }
            }
        }
    }

    pub fn cut(&mut self, reason: IncompleteReason, out: &mut Vec<Output>) {
        match std::mem::replace(&mut self.phase, Phase::Idle) {
            Phase::Idle => {}
            Phase::Run(r) => self.end(r, Some(reason), out),
        }
    }

    pub fn abandon_quiet_ms(&self) -> i64 {
        self.p.abandon_quiet_ms
    }

    pub fn open_cycle(&self) -> Option<i64> {
        match &self.phase {
            Phase::Run(r) if r.highs >= self.p.run_min_readings => Some(r.started_ms),
            _ => None,
        }
    }

    pub fn idle(&self) -> bool {
        matches!(self.phase, Phase::Idle)
    }

    pub fn restore(&mut self, open: &OpenCycle) {
        if let Phase::Run(r) = &mut self.phase
            && r.started_ms == open.started_ms
        {
            r.spans_gap |= open.spans_gap;
            r.boundary_uncertain |= open.boundary_uncertain;
        }
    }

    fn start_run(&mut self, t: &Tick, out: &mut Vec<Output>) {
        let mut r = Run {
            started_ms: t.ts_ms,
            highs: 1,
            last_high_ms: t.ts_ms,
            total: Tally::start(t),
            at_last_high: Tally::start(t),
            below_since: None,
            gap_before: t.gap_from.map(|from_ms| (from_ms, t.ts_ms)),
            gap_inside: None,
            end_in_gap: false,
            spans_gap: false,
            boundary_uncertain: false,
        };
        if self.p.run_min_readings <= 1 {
            r.open(out);
        }
        self.phase = Phase::Run(r);
    }

    /// Ends the run at its last high reading: a cycle if it opened, otherwise a spike.
    fn end(&self, r: Run, reason: Option<IncompleteReason>, out: &mut Vec<Output>) {
        let (energy_wh, peak_w) = (r.at_last_high.energy_wh, r.at_last_high.peak_w);
        if r.highs < self.p.run_min_readings {
            out.push(Output::Unrecognised {
                started_ms: r.started_ms,
                ended_ms: r.last_high_ms,
                energy_wh,
                peak_w,
            });
            return;
        }
        let reason = reason
            .or(r.end_in_gap.then_some(IncompleteReason::EndInGap))
            .or(r.gap_before.map(|_| IncompleteReason::StartInGap));
        out.push(Output::Closed {
            started_ms: r.started_ms,
            ended_ms: r.last_high_ms,
            reason,
            energy_wh,
            peak_w,
        });
    }
}

impl Run {
    fn open(&mut self, out: &mut Vec<Output>) {
        out.push(Output::Opened {
            started_ms: self.started_ms,
        });
        for (from_ms, to_ms) in [self.gap_before, self.gap_inside].into_iter().flatten() {
            out.push(Output::GapSeen {
                from_ms,
                to_ms,
                cycle: Some(self.started_ms),
            });
        }
        if self.gap_inside.is_some() {
            self.flag_spans_gap(out);
        }
    }

    /// Power on both sides of a gap: one run across it.
    fn spans(&mut self, from_ms: i64, to_ms: i64, run_min: u32, out: &mut Vec<Output>) {
        if self.highs >= run_min {
            self.flag_spans_gap(out);
        } else {
            self.gap_inside = Some((from_ms, to_ms));
        }
    }

    fn flag_spans_gap(&mut self, out: &mut Vec<Output>) {
        if !self.spans_gap {
            self.spans_gap = true;
            out.push(Output::Flagged {
                started_ms: self.started_ms,
                flag: CycleFlag::SpansGap,
            });
        }
    }
}
