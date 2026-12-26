//! One task per enabled meter (001 FR-016): reads all its channels about once a second, stores the
//! readings with server timestamps (FR-017), checks the MAC (R5) and witnesses every loss of
//! metering (US2): of the whole meter in `witness.rs`, of one channel in `channels.rs`.

use laravel::str::Uuid;
use std::sync::Arc;

use tokio::sync::watch;

use super::channels::{Channel, ChannelTracker, On};
use super::conf::{ConnKey, Deps, MeterConf, POLL_MS, STOPPED_MIN_MS, TickError};
use super::rediscovery::REDISCOVER_AFTER_MS;
use super::rules::{GapTracker, Sample};
use crate::services::clock::slept_ms;
use crate::services::live_feed::ChannelLive;
use crate::services::meter_driver::{self, ChannelRead, DriverError, MeterConnection, MeterRead};
use crate::support::Mac;

pub(super) struct OpenGap {
    pub id: Uuid,
    pub cause: crate::models::GapCause,
    pub detail: String,
}

pub(super) struct Poller {
    pub deps: Arc<Deps>,
    pub conf: MeterConf,
    pub conn: Option<Box<dyn MeterConnection>>,
    pub conn_key: Option<ConnKey>,
    pub tracker: GapTracker,
    pub gap: Option<OpenGap>,
    pub last_err: Option<TickError>,
    /// No login attempt before this (mono ms) after the meter rejected the credentials.
    pub auth_retry_at: Option<i64>,
    /// What this poller last wrote of the login or the password (None: not yet).
    pub sign_in_ok: Option<bool>,
    /// (mono, boot) at the previous tick, to notice host sleep.
    prev_clock: Option<(i64, i64)>,
    /// Mono ms of the first failed tick since the last reading.
    failing_since: Option<i64>,
    /// The other device answering at this address, already recorded as `wrong_meter`.
    pub wrong_seen: Option<Mac>,
    /// By number.
    pub channels: Vec<Channel>,
}

pub async fn run(deps: Arc<Deps>, mut conf_rx: watch::Receiver<MeterConf>) {
    let conf = conf_rx.borrow_and_update().clone();
    let (mono, wall) = (deps.clock.mono_ms(), deps.clock.wall_ms());
    let threshold = conf.gap_threshold_ms;
    let channel = |conf| Channel::new(conf, ChannelTracker::new(threshold, mono, wall));
    let mut p = Poller {
        deps: deps.clone(),
        tracker: GapTracker::new(threshold, mono, wall),
        channels: conf.channels.iter().copied().map(channel).collect(),
        conf,
        conn: None,
        conn_key: None,
        gap: None,
        last_err: None,
        auth_retry_at: None,
        sign_in_ok: None,
        prev_clock: None,
        failing_since: None,
        wrong_seen: None,
    };
    p.follow_machines(wall).await;
    p.publish_all(|l| l.since_ms = wall);
    let mut next = mono;
    loop {
        tokio::select! {
            // A configuration change wins over a due tick, so the tick uses the new one.
            biased;
            changed = conf_rx.changed() => {
                if changed.is_err() {
                    return;
                }
                let conf = conf_rx.borrow_and_update().clone();
                p.configure(conf).await;
                continue;
            }
            _ = deps.clock.sleep_until(next) => {}
        }
        p.tick().await;
        let now = deps.clock.mono_ms();
        // After a tick that overran its slot, wait a full period.
        next = if next + POLL_MS >= now {
            next + POLL_MS
        } else {
            now + POLL_MS
        };
    }
}

impl Poller {
    async fn configure(&mut self, conf: MeterConf) {
        if conf.connection_key() != self.conf.connection_key() {
            // New address or password: try it now.
            self.auth_retry_at = None;
            self.sign_in_ok = None;
        }
        self.tracker.set_threshold(conf.gap_threshold_ms);
        for (channel, new) in self.channels.iter_mut().zip(&conf.channels) {
            channel.conf = *new;
            channel.tracker.set_threshold(conf.gap_threshold_ms);
        }
        self.conf = conf;
        self.follow_machines(self.deps.clock.wall_ms()).await;
    }

    async fn follow_machines(&mut self, wall: i64) {
        let on = On {
            deps: &self.deps,
            conf: &self.conf,
        };
        for channel in &mut self.channels {
            channel.follow_machine(on, wall).await;
        }
    }

    /// Changes what the live screens know of every channel.
    pub fn publish_all(&self, f: impl Fn(&mut ChannelLive)) {
        let on = On {
            deps: &self.deps,
            conf: &self.conf,
        };
        for channel in &self.channels {
            channel.publish(on, &f);
        }
    }

    async fn tick(&mut self) {
        let start = (self.deps.clock.mono_ms(), self.deps.clock.boot_ms());
        let backoff = self.auth_retry_at.is_some_and(|at| start.0 < at);
        let result = if backoff {
            Err(self
                .last_err
                .clone()
                .unwrap_or(TickError::Driver(DriverError::Auth)))
        } else {
            self.poll().await
        };
        let wall = self.deps.clock.wall_ms();
        let mono = self.deps.clock.mono_ms();
        if let Some(prev) = self.prev_clock.replace(start) {
            let slept = slept_ms(start.0 - prev.0, start.1 - prev.1);
            if slept >= STOPPED_MIN_MS && !self.tracker.gap_open() {
                self.host_slept(slept, wall, mono).await;
            }
        }
        match result {
            Ok(read) => self.on_reading(read, wall, mono).await,
            Err(e) => {
                self.on_error(e, backoff, mono).await;
                let on = On {
                    deps: &self.deps,
                    conf: &self.conf,
                };
                for channel in &mut self.channels {
                    channel.quiet(on, wall).await;
                }
            }
        }
        self.publish_all(|l| l.tick_mono = mono);
    }

    async fn on_reading(&mut self, read: MeterRead, wall: i64, mono: i64) {
        // One that is missing in the answer tells nothing; one more than the meter had is ignored.
        let told = (0..self.channels.len()).map(|i| read.channels.get(i));
        let told: Vec<_> = told
            .map(|channel| match channel {
                Some(ChannelRead::Sample(sample)) => Ok(*sample),
                Some(ChannelRead::Silent(why)) => Err(why.as_str()),
                None => Err("it is not in the answer"),
            })
            .collect();
        if let Err(e) = self.store(&told, wall).await {
            tracing::warn!(meter = %self.conf.at.meter, error = %e, "cannot store reading");
            return;
        }
        self.last_err = None;
        self.auth_retry_at = None;
        self.failing_since = None;
        self.wrong_seen = None;
        self.set_sign_in(true, "meter accepted the credentials")
            .await;
        self.follow_open(read.open).await;
        let was_out = self.tracker.gap_open();
        let sample = Sample {
            mono_ms: mono,
            wall_ms: wall,
            running_s: read.running_s,
        };
        for a in self.tracker.on_ok(sample) {
            self.apply(a).await;
        }
        let on = On {
            deps: &self.deps,
            conf: &self.conf,
        };
        for (channel, told) in self.channels.iter_mut().zip(told) {
            if was_out {
                channel.tracker.rebase(mono, wall);
            }
            match told {
                Ok(sample) => {
                    let reading = channel.reading(on, sample, wall);
                    channel.told(on, reading, mono).await;
                }
                Err(why) => channel.silent(on, why, wall, mono).await,
            }
        }
    }

    /// Stores what the channels told, and feeds it to the cycles of their machines.
    async fn store(
        &mut self,
        told: &[Result<meter_driver::Sample, &str>],
        wall: i64,
    ) -> laravel::Result<()> {
        let on = On {
            deps: &self.deps,
            conf: &self.conf,
        };
        for (channel, told) in self.channels.iter_mut().zip(told) {
            let Ok(sample) = *told else { continue };
            let reading = channel.reading(on, sample, wall);
            reading.record().await?;
            channel.follow_sign(sample.power_w).await;
            channel.detect(on, wall, reading.power_w).await;
        }
        Ok(())
    }

    async fn on_error(&mut self, e: TickError, backoff: bool, mono: i64) {
        let since = *self.failing_since.get_or_insert(mono);
        if !backoff {
            if let TickError::Driver(_) = e {
                // Reconnect on the next attempt.
                self.conn = None;
            }
            tracing::debug!(meter = %self.conf.at.meter, error = %e.detail(), "poll failed");
            if let TickError::Driver(refusal) = &e
                && refusal.refused()
            {
                self.auth_retry_at = Some(mono + self.retry_after_refusal());
                self.set_sign_in(false, "meter rejected the stored password")
                    .await;
            }
            self.last_err = Some(e.clone());
        }
        if let Some(a) = self.tracker.on_fail(mono) {
            self.apply(a).await;
        }
        if backoff {
            return;
        }
        let rediscover = match &e {
            TickError::WrongMeter(mac) => {
                if self.wrong_seen != Some(*mac) {
                    self.wrong_meter(*mac).await;
                }
                true
            }
            TickError::NoAddress
            | TickError::Driver(
                // What answers in a way no meter does may be another device by now.
                DriverError::Unreachable(_) | DriverError::Timeout | DriverError::Protocol(_),
            ) => mono - since >= REDISCOVER_AFTER_MS,
            _ => false,
        };
        if rediscover {
            self.rediscover().await;
        }
    }
}
