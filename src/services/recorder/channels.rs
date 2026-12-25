//! One channel of a meter that answers (022 research R12): its readings, whether it tells nothing
//! or its switch is off, and the cycles of its machine. While the whole meter is out nothing here
//! starts; that loss is the meter's (`witness.rs`).

use laravel::model::update;
use laravel::str::Uuid;

use super::conf::{ChannelConf, Deps, MeterConf};
use super::witness::{self, Loss};
use crate::models::{Closing, EventKind, GapCause, MeterChannel, Reading};
use crate::services::cycles::journal::Feed;
use crate::services::live_feed::{ChannelLive, PollState};
use crate::services::meter_driver::Sample;

/// Below this the sign of the power is noise (022 research R13).
const SIGN_FROM_W: f64 = 5.0;

/// What the poller must record of one channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelAction {
    /// Nothing told since the last answer, for longer than the threshold.
    OpenGap {
        started_ms: i64,
    },
    CloseGap {
        ended_ms: i64,
    },
    RelayOff {
        started_ms: i64,
    },
    RelayOn {
        ended_ms: i64,
    },
}

/// Pure, like `GapTracker`: only told of ticks at which the meter answered.
#[derive(Debug, Clone)]
pub struct ChannelTracker {
    threshold_ms: i64,
    last_mono: i64,
    last_wall: i64,
    silent: bool,
    off: bool,
}

impl ChannelTracker {
    pub fn new(threshold_ms: i64, mono_ms: i64, wall_ms: i64) -> Self {
        Self {
            threshold_ms,
            last_mono: mono_ms,
            last_wall: wall_ms,
            silent: false,
            off: false,
        }
    }

    pub fn set_threshold(&mut self, ms: i64) {
        self.threshold_ms = ms;
    }

    /// The whole meter was out, or the host slept, until now: that loss is recorded already.
    pub fn rebase(&mut self, mono_ms: i64, wall_ms: i64) {
        self.last_mono = mono_ms;
        self.last_wall = wall_ms;
    }

    /// The channel told its power. A channel without a switch says nothing of one, and is never
    /// switched off.
    pub fn on_sample(
        &mut self,
        relay_on: Option<bool>,
        mono_ms: i64,
        wall_ms: i64,
    ) -> Vec<ChannelAction> {
        let mut out = Vec::new();
        if self.silent {
            out.push(ChannelAction::CloseGap { ended_ms: wall_ms });
        }
        let off = relay_on == Some(false);
        if off && !self.off {
            out.push(ChannelAction::RelayOff {
                started_ms: wall_ms,
            });
        } else if self.off && !off {
            out.push(ChannelAction::RelayOn { ended_ms: wall_ms });
        }
        self.silent = false;
        self.off = off;
        self.rebase(mono_ms, wall_ms);
        out
    }

    /// The meter answered, but told nothing of this channel.
    pub fn on_silent(&mut self, mono_ms: i64) -> Option<ChannelAction> {
        if self.silent || mono_ms - self.last_mono <= self.threshold_ms {
            return None;
        }
        self.silent = true;
        Some(ChannelAction::OpenGap {
            started_ms: self.last_wall,
        })
    }
}

/// The meter a channel belongs to, for what the channel stores and tells.
#[derive(Clone, Copy)]
pub(super) struct On<'a> {
    pub deps: &'a Deps,
    pub conf: &'a MeterConf,
}

/// An open event; without an id when it could not be stored.
struct OpenLoss {
    id: Option<Uuid>,
    started_ms: i64,
}

pub(super) struct Channel {
    pub conf: ChannelConf,
    pub tracker: ChannelTracker,
    gap: Option<OpenLoss>,
    relay_off: Option<OpenLoss>,
    /// The cycle detector of its machine.
    pub cycles: Option<Feed>,
}

impl Channel {
    pub(super) fn new(conf: ChannelConf, tracker: ChannelTracker) -> Self {
        Self {
            conf,
            tracker,
            gap: None,
            relay_off: None,
            cycles: None,
        }
    }

    pub(super) fn publish(&self, on: On<'_>, f: impl FnOnce(&mut ChannelLive)) {
        let init = || ChannelLive {
            meter: on.conf.at.meter,
            shop: on.conf.at.shop,
            account: on.conf.account,
            machine: self.conf.machine,
            state: PollState::Recording,
            gap_cause: None,
            since_ms: on.deps.clock.wall_ms(),
            ip: None,
            last_reading: None,
            tick_mono: i64::MIN,
            status: None,
        };
        on.deps.live.update(self.conf.id, init, |l| {
            l.ip.clone_from(&on.conf.ip);
            l.account = on.conf.account;
            l.machine = self.conf.machine;
            f(l);
        });
    }

    /// What a tick stores of this channel. The meter gives the power a sign; its size is what the
    /// machine takes, whichever way the clamp sits.
    pub(super) fn reading(&self, on: On<'_>, sample: Sample, wall: i64) -> Reading {
        Reading {
            channel_id: self.conf.id,
            ts_ms: wall,
            shop_id: on.conf.at.shop,
            machine_id: self.conf.machine,
            power_w: sample.power_w.abs(),
            voltage_v: sample.voltage_v,
            current_a: sample.current_a,
            relay_on: sample.relay_on,
        }
    }

    /// Remembers which way the clamp sits, for the channel's hint on the site.
    pub(super) async fn follow_sign(&mut self, power_w: f64) {
        let reversed = power_w < 0.0;
        if power_w.abs() < SIGN_FROM_W || reversed == self.conf.reversed {
            return;
        }
        let changed = update!(
            MeterChannel::query().filter(MeterChannel::id.eq(self.conf.id)) { reversed }
        )
        .await;
        match changed {
            Ok(_) => self.conf.reversed = reversed,
            Err(e) => {
                tracing::warn!(channel = %self.conf.id, error = %e, "cannot store the clamp's way")
            }
        }
    }

    /// Its power is stored as `reading`: ends a silence, and follows the switch.
    pub(super) async fn told(&mut self, on: On<'_>, reading: Reading, mono: i64) {
        let wall = reading.ts_ms;
        for action in self.tracker.on_sample(reading.relay_on, mono, wall) {
            self.apply(on, action, "").await;
        }
        let state = match reading.relay_on {
            Some(false) => PollState::RelayOff,
            _ => PollState::Recording,
        };
        self.publish(on, |l| {
            if l.state != state {
                l.since_ms = wall;
            }
            l.state = state;
            l.gap_cause = None;
            l.last_reading = Some(reading);
        });
    }

    /// The meter answered without a value for this channel.
    pub(super) async fn silent(&mut self, on: On<'_>, why: &str, wall: i64, mono: i64) {
        if let Some(action) = self.tracker.on_silent(mono) {
            self.apply(on, action, why).await;
        }
        self.quiet(on, wall).await;
        let since = self.gap.as_ref().map(|gap| gap.started_ms);
        self.publish(on, |l| match since {
            Some(since_ms) => {
                l.state = PollState::Gap;
                l.gap_cause = Some(GapCause::MeterError);
                l.since_ms = since_ms;
            }
            // The whole meter is back, and this channel has yet to tell something.
            None if l.state == PollState::Gap => {
                l.state = PollState::Recording;
                l.gap_cause = None;
                l.since_ms = wall;
            }
            None => {}
        });
    }

    async fn apply(&mut self, on: On<'_>, action: ChannelAction, why: &str) {
        match action {
            ChannelAction::OpenGap { started_ms } => {
                let detail = format!("the meter answers, but not for this channel: {why}");
                let loss = Loss::open(
                    EventKind::Gap,
                    Some(GapCause::MeterError),
                    started_ms,
                    detail,
                );
                self.gap = Some(self.open(on, loss).await);
            }
            ChannelAction::RelayOff { started_ms } => {
                let detail = "meter relay switched off".to_owned();
                let loss = Loss::open(EventKind::RelayOff, None, started_ms, detail);
                self.relay_off = Some(self.open(on, loss).await);
            }
            ChannelAction::CloseGap { ended_ms } => close(self.gap.take(), ended_ms).await,
            ChannelAction::RelayOn { ended_ms } => close(self.relay_off.take(), ended_ms).await,
        }
    }

    async fn open(&self, on: On<'_>, loss: Loss) -> OpenLoss {
        let mut at = on.conf.at;
        at.machine = self.conf.machine;
        OpenLoss {
            started_ms: loss.started_ms,
            id: witness::record(at, Some(self.conf.id), loss).await,
        }
    }
}

async fn close(open: Option<OpenLoss>, ended_ms: i64) {
    if let Some(id) = open.and_then(|loss| loss.id) {
        witness::close(id, ended_ms, Closing::default()).await;
    }
}
