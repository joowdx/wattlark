//! One task per enabled device (FR-016): polls about once a second, stores readings with server
//! timestamps (FR-017), checks the MAC (R5), fills a missing model, and opens a gap when no
//! reading arrives for longer than the shop's threshold.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use tokio::sync::watch;
use wattlark_core::{AccountId, DeviceId, EventId, Mac, MachineId, Reading, ShopId};
use wattlark_drivers::{
    Credentials, DeviceInfo, DriverConfig, DriverError, DriverRegistry, Meter, PlugDriver,
};

use crate::secrets::MasterKey;
use crate::state::{DeviceLive, LiveState, PollState};
use crate::store::Store;
use crate::store::audit::{self, AuditWrite};
use crate::store::devices;
use crate::store::events::{CloseEvent, NewEvent};
use crate::time::SharedClock;
use crate::writer::WriterHandle;

pub const POLL_MS: i64 = 1000;
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);

/// Everything pollers share.
pub struct Deps {
    pub store: Store,
    pub clock: SharedClock,
    pub key: MasterKey,
    pub registry: DriverRegistry,
    pub writer: WriterHandle,
    pub live: LiveState,
}

type ConnKey = (String, Option<String>, Option<(String, [u8; 32])>);

/// A device's configuration as the poller sees it; the supervisor pushes a new one on change.
#[derive(Clone)]
pub struct DeviceConf {
    pub device: DeviceId,
    pub shop: ShopId,
    pub machine: Option<MachineId>,
    pub mac: Mac,
    pub driver: String,
    pub account: AccountId,
    pub model_known: bool,
    pub ip: Option<String>,
    /// None when the stored password cannot be decrypted.
    pub credentials: Option<Credentials>,
    pub gap_threshold_ms: i64,
}

impl DeviceConf {
    /// What forces a new driver when it changes. The password is kept only as a digest.
    fn connection_key(&self) -> ConnKey {
        use sha2::{Digest, Sha256};
        (
            self.driver.clone(),
            self.ip.clone(),
            self.credentials.as_ref().map(|c| {
                (
                    c.login.clone(),
                    Sha256::digest(c.password.expose().as_bytes()).into(),
                )
            }),
        )
    }
}

/// Why a tick produced no reading.
#[derive(Debug, Clone)]
enum TickError {
    NoAddress,
    NoCredentials,
    Driver(DriverError),
    WrongDevice(Mac),
}

impl TickError {
    fn cause(&self) -> &'static str {
        match self {
            Self::NoAddress | Self::Driver(DriverError::Unreachable(_) | DriverError::Timeout) => {
                "plug_unreachable"
            }
            Self::NoCredentials | Self::Driver(DriverError::Auth) => "auth_failed",
            Self::Driver(DriverError::Protocol(_)) | Self::WrongDevice(_) => "plug_error",
        }
    }

    fn detail(&self) -> String {
        match self {
            Self::NoAddress => "no known address".into(),
            Self::NoCredentials => "stored password cannot be decrypted".into(),
            Self::Driver(e) => e.to_string(),
            Self::WrongDevice(m) => format!("device at this address has MAC {m}"),
        }
    }
}

struct Poller {
    deps: Arc<Deps>,
    conf: DeviceConf,
    driver: Option<Box<dyn PlugDriver>>,
    driver_key: Option<ConnKey>,
    last_ok_mono: i64,
    last_ok_wall: i64,
    gap: Option<EventId>,
}

pub async fn run(deps: Arc<Deps>, mut conf_rx: watch::Receiver<DeviceConf>) {
    let conf = conf_rx.borrow_and_update().clone();
    let now_mono = deps.clock.mono_ms();
    let now_wall = deps.clock.wall_ms();
    let mut p = Poller {
        deps: deps.clone(),
        conf,
        driver: None,
        driver_key: None,
        last_ok_mono: now_mono,
        last_ok_wall: now_wall,
        gap: None,
    };
    p.publish(|l| {
        l.state = PollState::Recording;
        l.since_ms = now_wall;
    });
    let mut next = now_mono;
    loop {
        tokio::select! {
            // A configuration change wins over a due tick, so the tick uses the new one.
            biased;
            changed = conf_rx.changed() => {
                if changed.is_err() {
                    return;
                }
                p.conf = conf_rx.borrow_and_update().clone();
                continue;
            }
            _ = deps.clock.sleep_until(next) => {}
        }
        p.tick().await;
        let now = deps.clock.mono_ms();
        // MissedTickBehavior::Delay: after a late tick, wait a full period.
        next = if next + POLL_MS > now {
            next + POLL_MS
        } else {
            now + POLL_MS
        };
    }
}

impl Poller {
    fn publish(&self, f: impl FnOnce(&mut DeviceLive)) {
        let ip = self.conf.ip.clone();
        let now = self.deps.clock.wall_ms();
        self.deps.live.update(
            self.conf.device,
            || DeviceLive {
                state: PollState::Recording,
                gap_cause: None,
                since_ms: now,
                ip: None,
                last_reading: None,
                tick_mono: i64::MIN,
            },
            |l| {
                l.ip = ip;
                f(l);
            },
        );
    }

    fn ensure_driver(&mut self) -> Result<&mut Box<dyn PlugDriver>, TickError> {
        let key = self.conf.connection_key();
        if self.driver_key.as_ref() != Some(&key) {
            self.driver = None;
            self.driver_key = Some(key);
        }
        if self.driver.is_none() {
            let ip = self.conf.ip.clone().ok_or(TickError::NoAddress)?;
            let credentials = self
                .conf
                .credentials
                .clone()
                .ok_or(TickError::NoCredentials)?;
            let cfg = DriverConfig {
                ip,
                credentials,
                timeout: REQUEST_TIMEOUT,
            };
            let d = self
                .deps
                .registry
                .create(&self.conf.driver, cfg)
                .ok_or_else(|| {
                    TickError::Driver(DriverError::Protocol("unsupported driver".into()))
                })?;
            self.driver = Some(d);
        }
        Ok(self.driver.as_mut().expect("set above"))
    }

    async fn poll(&mut self) -> Result<(DeviceInfo, Meter), TickError> {
        let d = self.ensure_driver()?;
        let info = d.info().await.map_err(TickError::Driver)?;
        let meter = d.read().await.map_err(TickError::Driver)?;
        if info.mac != self.conf.mac {
            return Err(TickError::WrongDevice(info.mac));
        }
        Ok((info, meter))
    }

    async fn tick(&mut self) {
        let result = self.poll().await;
        let wall = self.deps.clock.wall_ms();
        let mono = self.deps.clock.mono_ms();
        match result {
            Ok((info, meter)) => self.on_reading(info, meter, wall, mono).await,
            Err(e) => self.on_error(e, wall, mono).await,
        }
        self.publish(|l| l.tick_mono = mono);
    }

    async fn on_reading(&mut self, info: DeviceInfo, meter: Meter, wall: i64, mono: i64) {
        let reading = match Reading::new(
            wall,
            meter.power_w,
            meter.voltage_v,
            meter.current_a,
            info.relay_on,
            info.on_time_s,
        ) {
            Ok(r) => r,
            Err(e) => {
                let err = TickError::Driver(DriverError::Protocol(e.to_string()));
                return self.on_error(err, wall, mono).await;
            }
        };
        if !self.conf.model_known {
            self.fill_model(&info.model, wall).await;
        }
        let c = &self.conf;
        if self
            .deps
            .writer
            .reading(c.device, c.shop, reading)
            .await
            .is_err()
        {
            return;
        }
        if let Some(id) = self.gap.take() {
            let _ = self
                .deps
                .writer
                .close_event(CloseEvent {
                    id,
                    ended_ms: wall,
                    cause: None,
                    detail: None,
                })
                .await;
        }
        self.last_ok_mono = mono;
        self.last_ok_wall = wall;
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

    async fn on_error(&mut self, e: TickError, wall: i64, mono: i64) {
        if let TickError::Driver(_) = e {
            // Reconnect on the next tick.
            self.driver = None;
        }
        tracing::debug!(device = %self.conf.device, error = %e.detail(), "poll failed");
        if self.gap.is_some() || mono - self.last_ok_mono <= self.conf.gap_threshold_ms {
            return;
        }
        let event = NewEvent {
            shop_id: self.conf.shop,
            device_id: Some(self.conf.device),
            machine_id: self.conf.machine,
            kind: "gap",
            cause: Some(e.cause()),
            started_ms: self.last_ok_wall,
            ended_ms: None,
            detail: e.detail(),
            actor_user_id: None,
        };
        if let Ok(id) = self.deps.writer.open_event(event).await {
            self.gap = Some(id);
            let started = self.last_ok_wall;
            let cause = e.cause();
            self.publish(|l| {
                l.state = PollState::Gap;
                l.gap_cause = Some(cause);
                l.since_ms = started;
            });
        }
        let _ = wall;
    }

    /// Fills a NULL model from the device's own report, audited as `device/update` (actor NULL).
    async fn fill_model(&mut self, model: &str, now: i64) {
        let r: sqlx::Result<()> = async {
            let mut tx = self.deps.store.begin().await?;
            if devices::fill_model(&mut tx, self.conf.device, model).await? {
                audit::append(
                    &mut tx,
                    now,
                    AuditWrite {
                        actor: None,
                        shop: Some(self.conf.shop),
                        entity: "device",
                        entity_id: self.conf.device.0,
                        action: "update",
                        data: json!({ "model": model }),
                    },
                )
                .await?;
            }
            tx.commit().await
        }
        .await;
        match r {
            Ok(()) => self.conf.model_known = true,
            Err(e) => tracing::warn!(device = %self.conf.device, error = %e, "cannot store model"),
        }
    }
}
