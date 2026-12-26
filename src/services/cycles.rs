//! Cycle detection (spec 002): one pure detector per machine, fed each stored reading in order.
//! It does no I/O and knows time only from reading timestamps (contracts/detector.md).

mod dryer;
pub mod journal;
pub mod strokes;
mod washer;

use crate::models::{CycleFlag, IncompleteReason, ProfileParams};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub ts_ms: i64,
    pub power_w: f64,
}

/// What the detector decided. Every time is the `ts_ms` of a sample it was fed (FR-007), and a
/// cycle is named by its `started_ms`, so the journal can apply outputs idempotently.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Output {
    Opened {
        started_ms: i64,
    },
    Flagged {
        started_ms: i64,
        flag: CycleFlag,
    },
    /// No readings for longer than the gap threshold. `cycle` is the cycle it touches, if any.
    GapSeen {
        from_ms: i64,
        to_ms: i64,
        cycle: Option<i64>,
    },
    Closed {
        started_ms: i64,
        ended_ms: i64,
        reason: Option<IncompleteReason>,
        energy_wh: f64,
        peak_w: f64,
    },
    Unrecognised {
        started_ms: i64,
        ended_ms: i64,
        energy_wh: f64,
        peak_w: f64,
    },
}

impl Output {
    /// The cycle this output opens, flags, links a gap to or closes.
    pub fn cycle(&self) -> Option<i64> {
        match *self {
            Self::Opened { started_ms }
            | Self::Flagged { started_ms, .. }
            | Self::Closed { started_ms, .. } => Some(started_ms),
            Self::GapSeen { cycle, .. } => cycle,
            Self::Unrecognised { .. } => None,
        }
    }
}

/// The open cycle as stored, for [`Detector::resume`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenCycle {
    pub started_ms: i64,
    pub spans_gap: bool,
    pub boundary_uncertain: bool,
}

/// One reading as a grammar sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tick {
    pub ts_ms: i64,
    pub power_w: f64,
    /// The previous reading is more than the gap threshold back.
    pub gap_from: Option<i64>,
    /// Energy since the previous reading (trapezoid), zero across a gap.
    pub step_wh: f64,
}

/// Energy and peak of a stretch of activity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Tally {
    pub energy_wh: f64,
    pub peak_w: f64,
}

impl Tally {
    pub fn add(&mut self, t: &Tick) {
        self.energy_wh += t.step_wh;
        self.peak_w = self.peak_w.max(t.power_w);
    }

    pub fn start(t: &Tick) -> Self {
        Self {
            energy_wh: 0.0,
            peak_w: t.power_w,
        }
    }
}

#[derive(Clone, Debug)]
enum Grammar {
    Washer(Box<washer::Washer>),
    Dryer(dryer::Dryer),
}

impl Grammar {
    fn new(params: &ProfileParams) -> Self {
        match params {
            ProfileParams::Washer(p) => Self::Washer(Box::new(washer::Washer::new(p.clone()))),
            ProfileParams::Dryer(p) => Self::Dryer(dryer::Dryer::new(p.clone())),
        }
    }

    fn feed(&mut self, t: Tick, out: &mut Vec<Output>) {
        match self {
            Self::Washer(g) => g.feed(t, out),
            Self::Dryer(g) => g.feed(t, out),
        }
    }

    /// Ends whatever activity is open, for `reason`.
    fn cut(&mut self, reason: IncompleteReason, out: &mut Vec<Output>) {
        match self {
            Self::Washer(g) => g.cut(reason, out),
            Self::Dryer(g) => g.cut(reason, out),
        }
    }

    fn abandon_quiet_ms(&self) -> i64 {
        match self {
            Self::Washer(g) => g.abandon_quiet_ms(),
            Self::Dryer(g) => g.abandon_quiet_ms(),
        }
    }

    fn open_cycle(&self) -> Option<i64> {
        match self {
            Self::Washer(g) => g.open_cycle(),
            Self::Dryer(g) => g.open_cycle(),
        }
    }

    fn idle(&self) -> bool {
        match self {
            Self::Washer(g) => g.idle(),
            Self::Dryer(g) => g.idle(),
        }
    }

    fn restore(&mut self, open: &OpenCycle) {
        match self {
            Self::Washer(g) => g.restore(open),
            Self::Dryer(g) => g.restore(open),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Detector {
    gap_ms: i64,
    grammar: Grammar,
    /// A profile change waits until no activity is pending: a profile is fixed from the start
    /// of an activity to its end.
    next: Option<ProfileParams>,
    last: Option<Sample>,
}

impl Detector {
    pub fn new(params: &ProfileParams, gap_ms: i64) -> Self {
        Self {
            gap_ms,
            grammar: Grammar::new(params),
            next: None,
            last: None,
        }
    }

    /// Rebuilds a detector after a restart by replaying the stored readings from the open
    /// cycle's start, or from the end of the last closed record. `prev` is the reading just
    /// before them: it is not replayed, it only shows whether a gap came first. The replay's
    /// outputs come back: mostly what is stored already, but a profile changed before the
    /// restart may find a run the stored rows miss.
    pub fn resume(
        params: &ProfileParams,
        gap_ms: i64,
        open: Option<OpenCycle>,
        prev: Option<Sample>,
        readings: impl IntoIterator<Item = Sample>,
    ) -> (Self, Vec<Output>) {
        let mut d = Self::new(params, gap_ms);
        d.last = prev;
        let out = readings.into_iter().flat_map(|s| d.feed(s)).collect();
        if let Some(open) = open {
            d.grammar.restore(&open);
        }
        (d, out)
    }

    pub fn feed(&mut self, s: Sample) -> Vec<Output> {
        let mut out = Vec::new();
        if self.last.is_some_and(|prev| s.ts_ms <= prev.ts_ms) {
            return out;
        }
        self.abandon_if_quiet(s.ts_ms, &mut out);
        let (gap_from, step_wh) = match self.last {
            Some(prev) if s.ts_ms - prev.ts_ms > self.gap_ms => (Some(prev.ts_ms), 0.0),
            Some(prev) => (
                None,
                (prev.power_w + s.power_w) / 2.0 * (s.ts_ms - prev.ts_ms) as f64 / 3_600_000.0,
            ),
            None => (None, 0.0),
        };
        if let Some(from_ms) = gap_from {
            out.push(Output::GapSeen {
                from_ms,
                to_ms: s.ts_ms,
                cycle: self.grammar.open_cycle(),
            });
        }
        self.last = Some(s);
        let tick = Tick {
            ts_ms: s.ts_ms,
            power_w: s.power_w,
            gap_from,
            step_wh,
        };
        self.grammar.feed(tick, &mut out);
        self.swap_if_idle();
        out
    }

    /// The meter measuring this machine changed: an open cycle can no longer be finished.
    pub fn meter_changed(&mut self) -> Vec<Output> {
        let mut out = Vec::new();
        self.grammar.cut(IncompleteReason::MeterChanged, &mut out);
        self.last = None;
        self.swap_if_idle();
        out
    }

    /// No reading has come by `ts_ms`. Once the profile's abandon wait has passed in silence,
    /// the open activity ends in the gap, as a replay ends it when the next reading comes
    /// (US3-AS8).
    pub fn quiet_until(&mut self, ts_ms: i64) -> Vec<Output> {
        let mut out = Vec::new();
        self.abandon_if_quiet(ts_ms, &mut out);
        out
    }

    /// The meter stopped metering (it was disabled): the open activity ends in the gap at once.
    pub fn stopped(&mut self) -> Vec<Output> {
        let mut out = Vec::new();
        self.grammar.cut(IncompleteReason::EndInGap, &mut out);
        self.swap_if_idle();
        out
    }

    fn abandon_if_quiet(&mut self, ts_ms: i64, out: &mut Vec<Output>) {
        if self
            .last
            .is_some_and(|prev| ts_ms - prev.ts_ms >= self.grammar.abandon_quiet_ms())
        {
            self.grammar.cut(IncompleteReason::EndInGap, out);
            self.swap_if_idle();
        }
    }

    /// Uses `params` from the next activity on.
    pub fn set_profile(&mut self, params: &ProfileParams) {
        self.next = Some(params.clone());
        self.swap_if_idle();
    }

    pub fn open_cycle(&self) -> Option<i64> {
        self.grammar.open_cycle()
    }

    /// A profile set by [`Self::set_profile`] still waits for the activity to end.
    pub fn profile_pending(&self) -> bool {
        self.next.is_some()
    }

    fn swap_if_idle(&mut self) {
        if self.grammar.idle()
            && let Some(params) = self.next.take()
        {
            self.grammar = Grammar::new(&params);
        }
    }
}
