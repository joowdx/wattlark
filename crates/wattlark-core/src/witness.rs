//! Witness events and the per-device gap state machine (data-model.md events and State
//! transitions, research.md R2). Pure: the poller feeds it poll outcomes with timestamps and
//! carries out the [`Action`]s it returns.

/// `events.kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    Gap,
    RelayOff,
    PlugRestarted,
    AddressChanged,
    WrongDevice,
    DeviceDisabled,
    DeviceEnabled,
    ClockAdjusted,
    StorageLow,
}

impl EventKind {
    pub const ALL: [Self; 9] = [
        Self::Gap,
        Self::RelayOff,
        Self::PlugRestarted,
        Self::AddressChanged,
        Self::WrongDevice,
        Self::DeviceDisabled,
        Self::DeviceEnabled,
        Self::ClockAdjusted,
        Self::StorageLow,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gap => "gap",
            Self::RelayOff => "relay_off",
            Self::PlugRestarted => "plug_restarted",
            Self::AddressChanged => "address_changed",
            Self::WrongDevice => "wrong_device",
            Self::DeviceDisabled => "device_disabled",
            Self::DeviceEnabled => "device_enabled",
            Self::ClockAdjusted => "clock_adjusted",
            Self::StorageLow => "storage_low",
        }
    }
}

/// `events.cause` for gaps, in the diagnosis order of research.md R6 (after `server_stopped`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GapCause {
    ServerStopped,
    ServerOffline,
    RouterUnreachable,
    PlugUnreachable,
    PlugError,
    AuthFailed,
    PlugRestarted,
}

impl GapCause {
    pub const ALL: [Self; 7] = [
        Self::ServerStopped,
        Self::ServerOffline,
        Self::RouterUnreachable,
        Self::PlugUnreachable,
        Self::PlugError,
        Self::AuthFailed,
        Self::PlugRestarted,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.as_str() == s)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ServerStopped => "server_stopped",
            Self::ServerOffline => "server_offline",
            Self::RouterUnreachable => "router_unreachable",
            Self::PlugUnreachable => "plug_unreachable",
            Self::PlugError => "plug_error",
            Self::AuthFailed => "auth_failed",
            Self::PlugRestarted => "plug_restarted",
        }
    }
}

/// How far the plug's on-time may lag the time since the last reading before it counts as a
/// restart (request latency and whole-second rounding).
pub const RESTART_SLACK_MS: i64 = 2_000;

/// One good poll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub mono_ms: i64,
    pub wall_ms: i64,
    pub relay_on: bool,
    pub on_time_s: Option<u64>,
}

/// What the poller must record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Open a gap starting at the last good reading; the caller diagnoses its cause.
    OpenGap {
        started_ms: i64,
    },
    /// Close the open gap. `restarted` refines its cause to `plug_restarted` with this detail.
    CloseGap {
        ended_ms: i64,
        restarted: Option<String>,
    },
    RelayOff {
        started_ms: i64,
    },
    RelayOn {
        ended_ms: i64,
    },
    /// A restart seen without a gap: an instant `plug_restarted` event.
    Restarted {
        at_ms: i64,
        detail: String,
    },
}

#[derive(Debug, Clone)]
pub struct GapTracker {
    threshold_ms: i64,
    last_ok_mono: i64,
    last_ok_wall: i64,
    /// Relay and on-time at the last good reading.
    last: Option<(bool, Option<u64>)>,
    failed_since_ok: bool,
    gap_open: bool,
    relay_off_open: bool,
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
            relay_off_open: false,
        }
    }

    pub fn set_threshold(&mut self, ms: i64) {
        self.threshold_ms = ms;
    }

    pub fn gap_open(&self) -> bool {
        self.gap_open
    }

    pub fn relay_off_open(&self) -> bool {
        self.relay_off_open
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
        if !s.relay_on && !self.relay_off_open {
            self.relay_off_open = true;
            out.push(Action::RelayOff {
                started_ms: s.wall_ms,
            });
        } else if s.relay_on && self.relay_off_open {
            self.relay_off_open = false;
            out.push(Action::RelayOn {
                ended_ms: s.wall_ms,
            });
        }
        self.last_ok_mono = s.mono_ms;
        self.last_ok_wall = s.wall_ms;
        self.last = Some((s.relay_on, s.on_time_s));
        self.failed_since_ok = false;
        self.gap_open = false;
        out
    }

    /// research.md R2: on-time went backwards, or is shorter than the time since the last
    /// reading, while the relay was last seen on and is on now (no switch-off observed).
    fn restart_detail(&self, s: &Sample) -> Option<String> {
        let (Some((true, Some(prev))), Some(now), true) = (self.last, s.on_time_s, s.relay_on)
        else {
            return None;
        };
        let elapsed_ms = s.mono_ms - self.last_ok_mono;
        let now_ms = i64::try_from(now).unwrap_or(i64::MAX).saturating_mul(1000);
        if !(now + 1 < prev || now_ms.saturating_add(RESTART_SLACK_MS) < elapsed_ms) {
            return None;
        }
        let seen = format!("plug on-time went from {prev} s to {now} s");
        Some(if self.gap_open {
            format!(
                "{seen} across the gap: power was lost or the plug was unplugged; a relay \
                 switch-off while it was unreachable cannot be ruled out"
            )
        } else if self.failed_since_ok {
            format!(
                "{seen} while polls were failing: power was lost or the plug was unplugged; a \
                 relay switch-off cannot be ruled out"
            )
        } else {
            format!("{seen} between consecutive readings: power was lost briefly")
        })
    }
}
