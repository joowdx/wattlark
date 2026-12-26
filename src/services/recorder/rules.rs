//! The gap state machine of a whole meter (001 data-model State transitions, research R2). Pure:
//! the poller feeds it poll outcomes with timestamps and carries out the [`Action`]s it returns.
//! What concerns one channel of a meter that answers is in `channels.rs`.

/// How far the meter's on-time may lag the time since the last reading before it counts as a
/// restart (request latency and whole-second rounding).
pub const RESTART_SLACK_MS: i64 = 2_000;

/// One good poll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub mono_ms: i64,
    pub wall_ms: i64,
    /// How long the meter runs, if it tells: one that counts the time its switch is on tells
    /// nothing while it is off, so switching it on again is no restart.
    pub running_s: Option<u64>,
}

/// What the poller must record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Open a gap starting at the last good reading; the caller diagnoses its cause.
    OpenGap { started_ms: i64 },
    /// Close the open gap. `restarted` refines its cause to `meter_restarted` with this detail.
    CloseGap {
        ended_ms: i64,
        restarted: Option<String>,
    },
    /// A restart seen without a gap: an instant `meter_restarted` event.
    Restarted { at_ms: i64, detail: String },
}

#[derive(Debug, Clone)]
pub struct GapTracker {
    threshold_ms: i64,
    last_ok_mono: i64,
    last_ok_wall: i64,
    /// The running time at the last good reading.
    last: Option<u64>,
    failed_since_ok: bool,
    gap_open: bool,
}

impl GapTracker {
    /// A tracker for a poller started at (`mono_ms`, `wall_ms`); a device that never answers
    /// gets a gap from that moment.
    pub fn new(threshold_ms: i64, mono_ms: i64, wall_ms: i64) -> Self {
        Self {
            threshold_ms,
            last_ok_mono: mono_ms,
            last_ok_wall: wall_ms,
            last: None,
            failed_since_ok: false,
            gap_open: false,
        }
    }

    pub fn set_threshold(&mut self, ms: i64) {
        self.threshold_ms = ms;
    }

    pub fn gap_open(&self) -> bool {
        self.gap_open
    }

    /// Wall time of the last good reading (or of the start).
    pub fn last_ok_wall(&self) -> i64 {
        self.last_ok_wall
    }

    /// Witnessing resumes at (`mono_ms`, `wall_ms`) after the host slept: a `server_stopped` gap
    /// already covers the time before, so a later gap must not start earlier.
    pub fn rebase(&mut self, mono_ms: i64, wall_ms: i64) {
        self.last_ok_mono = mono_ms;
        self.last_ok_wall = wall_ms;
    }

    /// A poll failed at `mono_ms`. Returns `OpenGap` once per outage, when the time since the
    /// last good reading passes the threshold.
    pub fn on_fail(&mut self, mono_ms: i64) -> Option<Action> {
        self.failed_since_ok = true;
        if self.gap_open || mono_ms - self.last_ok_mono <= self.threshold_ms {
            return None;
        }
        self.gap_open = true;
        Some(Action::OpenGap {
            started_ms: self.last_ok_wall,
        })
    }

    /// A poll succeeded.
    pub fn on_ok(&mut self, s: Sample) -> Vec<Action> {
        let mut out = Vec::new();
        let restart = self.restart_detail(&s);
        if self.gap_open {
            out.push(Action::CloseGap {
                ended_ms: s.wall_ms,
                restarted: restart,
            });
        } else if let Some(detail) = restart {
            out.push(Action::Restarted {
                at_ms: s.wall_ms,
                detail,
            });
        }
        self.last_ok_mono = s.mono_ms;
        self.last_ok_wall = s.wall_ms;
        self.last = s.running_s;
        self.failed_since_ok = false;
        self.gap_open = false;
        out
    }

    /// research.md R2: on-time went backwards, or is shorter than the time since the last
    /// reading, though it was told then and is told now (no switch-off observed).
    fn restart_detail(&self, s: &Sample) -> Option<String> {
        let (Some(prev), Some(now)) = (self.last, s.running_s) else {
            return None;
        };
        let elapsed_ms = s.mono_ms - self.last_ok_mono;
        let now_ms = i64::try_from(now).unwrap_or(i64::MAX).saturating_mul(1000);
        if !(now + 1 < prev || now_ms.saturating_add(RESTART_SLACK_MS) < elapsed_ms) {
            return None;
        }
        let seen = format!("meter on-time went from {prev} s to {now} s");
        Some(if self.gap_open {
            format!(
                "{seen} across the gap: power was lost or the meter was unplugged; a relay \
                 switch-off while it was unreachable cannot be ruled out"
            )
        } else if self.failed_since_ok {
            format!(
                "{seen} while polls were failing: power was lost or the meter was unplugged; a \
                 relay switch-off cannot be ruled out"
            )
        } else {
            format!("{seen} between consecutive readings: power was lost briefly")
        })
    }
}
