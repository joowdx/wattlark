//! One task per enabled meter (001 FR-016): polls about once a second, stores readings with server
//! timestamps (FR-017), checks the MAC (R5), fills a missing model and witnesses every loss of
//! metering (US2). The witnessing itself is in `witness.rs`.

use laravel::str::Uuid;
use std::sync::Arc;

use tokio::sync::watch;

use super::conf::{
    AUTH_RETRY_MS, ConnKey, Deps, MeterConf, POLL_MS, REQUEST_TIMEOUT, STOPPED_MIN_MS, TickError,
};
use super::rediscovery::REDISCOVER_AFTER_MS;
use super::rules::{GapTracker, Sample, check_meter};
use crate::actions::meters::{self, MeterRef};
use crate::models::Reading;
use crate::services::clock::slept_ms;
use crate::services::live_feed::{MeterLive, PollState};
use crate::services::plug_driver::{
    DeviceInfo, DriverError, Meter as Measured, PlugAddress, PlugConnection,
};
use crate::support::Mac;

pub(super) struct OpenGap {
    pub id: Uuid,
    pub cause: crate::models::GapCause,
    pub detail: String,
}

pub(super) struct Poller {
    pub deps: Arc<Deps>,
    pub conf: MeterConf,
    conn: Option<Box<dyn PlugConnection>>,
    conn_key: Option<ConnKey>,
    pub tracker: GapTracker,
    pub gap: Option<OpenGap>,
    pub relay_off: Option<Uuid>,
    pub last_err: Option<TickError>,
    /// No login attempt before this (mono ms) after the meter rejected the credentials.
    pub auth_retry_at: Option<i64>,
    /// What this poller last wrote to the account's status (None: not yet).
    pub account_ok: Option<bool>,
    /// (mono, boot) at the previous tick, to notice host sleep.
    prev_clock: Option<(i64, i64)>,
    /// Mono ms of the first failed tick since the last reading.
    failing_since: Option<i64>,
    /// The other device answering at this address, already recorded as `wrong_meter`.
    pub wrong_seen: Option<Mac>,
    /// The cycle detector of the machine this meter meters.
    pub cycles: Option<crate::services::cycles::journal::Feed>,
}

pub async fn run(deps: Arc<Deps>, mut conf_rx: watch::Receiver<MeterConf>) {
    let conf = conf_rx.borrow_and_update().clone();
    let (mono, wall) = (deps.clock.mono_ms(), deps.clock.wall_ms());
    let mut p = Poller {
        deps: deps.clone(),
        tracker: GapTracker::new(conf.gap_threshold_ms, mono, wall),
        conf,
        conn: None,
        conn_key: None,
        gap: None,
        relay_off: None,
        last_err: None,
        auth_retry_at: None,
        account_ok: None,
        prev_clock: None,
        failing_since: None,
        wrong_seen: None,
        cycles: None,
    };
    p.follow_machine(wall).await;
    p.publish(|l| {
        l.state = PollState::Recording;
        l.since_ms = wall;
    });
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
                if conf.connection_key() != p.conf.connection_key() {
                    // New address or password: try it now.
                    p.auth_retry_at = None;
                }
                p.tracker.set_threshold(conf.gap_threshold_ms);
                p.conf = conf;
                p.follow_machine(deps.clock.wall_ms()).await;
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
    pub fn publish(&self, f: impl FnOnce(&mut MeterLive)) {
        let ip = self.conf.ip.clone();
        let account = Some(self.conf.account);
        let MeterRef {
            meter,
            shop,
            machine,
        } = self.conf.at;
        let now = self.deps.clock.wall_ms();
        let init = || MeterLive {
            shop,
            account,
            machine,
            state: PollState::Recording,
            gap_cause: None,
            since_ms: now,
            ip: None,
            last_reading: None,
            tick_mono: i64::MIN,
            status: None,
        };
        self.deps.live.update(meter, init, |l| {
            l.ip = ip;
            l.machine = machine;
            f(l);
        });
    }

    fn connection(&mut self) -> Result<&mut Box<dyn PlugConnection>, TickError> {
        let key = self.conf.connection_key();
        if self.conn_key.as_ref() != Some(&key) {
            self.conn = None;
            self.conn_key = Some(key);
        }
        if self.conn.is_none() {
            let ip = self.conf.ip.clone().ok_or(TickError::NoAddress)?;
            let credentials = self
                .conf
                .credentials
                .clone()
                .ok_or(TickError::NoCredentials)?;
            let driver = self.deps.drivers.driver(&self.conf.driver).ok_or_else(|| {
                TickError::Driver(DriverError::Protocol("unsupported driver".into()))
            })?;
            let address = PlugAddress {
                ip,
                credentials,
                timeout: REQUEST_TIMEOUT,
            };
            self.conn = Some(driver.connect(address));
        }
        Ok(self.conn.as_mut().expect("set above"))
    }

    async fn poll(&mut self) -> Result<(DeviceInfo, Measured), TickError> {
        let c = self.connection()?;
        let info = c.info().await.map_err(TickError::Driver)?;
        let sample = c.read().await.map_err(TickError::Driver)?;
        if info.mac != self.conf.mac {
            return Err(TickError::WrongMeter(info.mac));
        }
        check_meter(sample.power_w, sample.voltage_v, sample.current_a)
            .map_err(|e| TickError::Driver(DriverError::Protocol(e)))?;
        Ok((info, sample))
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
            Ok((info, sample)) => self.on_reading(info, sample, wall, mono).await,
            Err(e) => {
                self.on_error(e, backoff, mono).await;
                self.quiet(wall).await;
            }
        }
        self.publish(|l| l.tick_mono = mono);
    }

    async fn on_reading(&mut self, info: DeviceInfo, sample: Measured, wall: i64, mono: i64) {
        if !self.conf.model_known {
            match meters::fill_model(self.conf.at, &info.model).await {
                Ok(_) => self.conf.model_known = true,
                Err(e) => {
                    tracing::warn!(meter = %self.conf.at.meter, error = %e, "cannot store model")
                }
            }
        }
        let reading = Reading {
            device_id: self.conf.at.meter,
            ts_ms: wall,
            shop_id: self.conf.at.shop,
            machine_id: self.conf.at.machine,
            power_w: sample.power_w,
            voltage_v: sample.voltage_v,
            current_a: sample.current_a,
            relay_on: info.relay_on,
        };
        if let Err(e) = reading.record().await {
            tracing::warn!(meter = %self.conf.at.meter, error = %e, "cannot store reading");
            return;
        }
        self.detect(wall, sample.power_w).await;
        self.last_err = None;
        self.auth_retry_at = None;
        self.failing_since = None;
        self.wrong_seen = None;
        self.set_account_status(true, "meter accepted the credentials")
            .await;
        let sample = Sample {
            mono_ms: mono,
            wall_ms: wall,
            relay_on: info.relay_on,
            on_time_s: info.on_time_s,
        };
        for a in self.tracker.on_ok(sample) {
            self.apply(a).await;
        }
        let state = if info.relay_on {
            PollState::Recording
        } else {
            PollState::RelayOff
        };
        self.publish(|l| {
            if l.state != state {
                l.since_ms = wall;
            }
            l.state = state;
            l.gap_cause = None;
            l.last_reading = Some(reading);
        });
    }

    async fn on_error(&mut self, e: TickError, backoff: bool, mono: i64) {
        let since = *self.failing_since.get_or_insert(mono);
        if !backoff {
            if let TickError::Driver(_) = e {
                // Reconnect on the next attempt.
                self.conn = None;
            }
            tracing::debug!(meter = %self.conf.at.meter, error = %e.detail(), "poll failed");
            if let TickError::Driver(DriverError::Auth) = e {
                self.auth_retry_at = Some(mono + AUTH_RETRY_MS);
                self.set_account_status(false, "meter rejected the stored password")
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
            | TickError::Driver(DriverError::Unreachable(_) | DriverError::Timeout) => {
                mono - since >= REDISCOVER_AFTER_MS
            }
            _ => false,
        };
        if rediscover {
            self.rediscover().await;
        }
    }
}
