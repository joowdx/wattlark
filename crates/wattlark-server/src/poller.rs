//! One task per enabled device (FR-016): polls about once a second, stores readings with server
//! timestamps (FR-017), checks the MAC (R5), fills a missing model, and witnesses every loss of
//! metering (US2): gaps with a diagnosed cause, relay switch-offs, plug restarts, host sleep and
//! the vendor account's status. A plug that stops answering, or whose address answers with another
//! MAC, is looked for on the LAN and followed to its new address (US4).

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use tokio::sync::watch;
use wattlark_core::witness::{Action, EventKind, GapCause, GapTracker, Sample};
use wattlark_core::{AccountId, DeviceId, EventId, Mac, MachineId, Reading, ShopId};
use wattlark_drivers::{
    Credentials, DeviceInfo, DriverConfig, DriverError, DriverRegistry, Meter, PlugDriver,
};

use crate::clock;
use crate::netdiag::NetDiag;
use crate::rediscovery::{REDISCOVER_AFTER_MS, Rediscovery};
use crate::secrets::MasterKey;
use crate::state::{DeviceLive, LiveState, PollState};
use crate::store::Store;
use crate::store::audit::{self, AuditWrite};
use crate::store::events::{self, CloseEvent, NewEvent};
use crate::store::{accounts, devices};
use crate::time::SharedClock;
use crate::writer::WriterHandle;

pub const POLL_MS: i64 = 1000;
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
/// After a rejected login, the plug is tried again at most this often (FR-020).
pub const AUTH_RETRY_MS: i64 = 60_000;

/// Everything pollers share.
pub struct Deps {
    pub store: Store,
    pub clock: SharedClock,
    pub key: MasterKey,
    pub registry: DriverRegistry,
    pub writer: WriterHandle,
    pub live: LiveState,
    pub netdiag: Arc<dyn NetDiag>,
    pub rediscovery: Rediscovery,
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
    fn detail(&self) -> String {
        match self {
            Self::NoAddress => "no known address".into(),
            Self::NoCredentials => "stored password cannot be decrypted".into(),
            Self::Driver(e) => e.to_string(),
            Self::WrongDevice(m) => format!("device at this address has MAC {m}"),
        }
    }
}

struct OpenGap {
    id: EventId,
    cause: GapCause,
    detail: String,
}

struct Poller {
    deps: Arc<Deps>,
    conf: DeviceConf,
    driver: Option<Box<dyn PlugDriver>>,
    driver_key: Option<ConnKey>,
    tracker: GapTracker,
    gap: Option<OpenGap>,
    relay_off: Option<EventId>,
    last_err: Option<TickError>,
    /// No login attempt before this (mono ms) after the plug rejected the credentials.
    auth_retry_at: Option<i64>,
    /// What this poller last wrote to the account's status (None: not yet).
    account_ok: Option<bool>,
    /// (mono, boot) at the previous tick, to notice host sleep.
    prev_clock: Option<(i64, i64)>,
    /// Mono ms of the first failed tick since the last reading.
    failing_since: Option<i64>,
    /// The other device answering at this address, already recorded as `wrong_device`.
    wrong_seen: Option<Mac>,
}

pub async fn run(deps: Arc<Deps>, mut conf_rx: watch::Receiver<DeviceConf>) {
    let conf = conf_rx.borrow_and_update().clone();
    let now_mono = deps.clock.mono_ms();
    let now_wall = deps.clock.wall_ms();
    let mut p = Poller {
        deps: deps.clone(),
        tracker: GapTracker::new(conf.gap_threshold_ms, now_mono, now_wall),
        conf,
        driver: None,
        driver_key: None,
        gap: None,
        relay_off: None,
        last_err: None,
        auth_retry_at: None,
        account_ok: None,
        prev_clock: None,
        failing_since: None,
        wrong_seen: None,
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
                let conf = conf_rx.borrow_and_update().clone();
                if conf.connection_key() != p.conf.connection_key() {
                    // New address or password: try it now.
                    p.auth_retry_at = None;
                }
                p.tracker.set_threshold(conf.gap_threshold_ms);
                p.conf = conf;
                continue;
            }
            _ = deps.clock.sleep_until(next) => {}
        }
        p.tick().await;
        let now = deps.clock.mono_ms();
        // MissedTickBehavior::Delay: after a tick that overran its slot, wait a full period.
        next = if next + POLL_MS >= now {
            next + POLL_MS
        } else {
            now + POLL_MS
        };
    }
}

impl Poller {
    fn publish(&self, f: impl FnOnce(&mut DeviceLive)) {
        let ip = self.conf.ip.clone();
        let (shop, machine) = (self.conf.shop, self.conf.machine);
        let now = self.deps.clock.wall_ms();
        self.deps.live.update(
            self.conf.device,
            || DeviceLive {
                shop,
                machine,
                state: PollState::Recording,
                gap_cause: None,
                since_ms: now,
                ip: None,
                last_reading: None,
                tick_mono: i64::MIN,
            },
            |l| {
                l.ip = ip;
                l.machine = machine;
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
            let slept = clock::slept_ms(start.0 - prev.0, start.1 - prev.1);
            if slept >= clock::STOPPED_MIN_MS && !self.tracker.gap_open() {
                self.host_slept(slept, wall, mono).await;
            }
        }
        match result {
            Ok((info, meter)) => self.on_reading(info, meter, wall, mono).await,
            Err(e) => self.on_error(e, backoff, mono).await,
        }
        self.publish(|l| l.tick_mono = mono);
    }

    fn event(&self, kind: EventKind, cause: Option<GapCause>, started: i64) -> NewEvent {
        NewEvent::device(
            self.conf.shop,
            self.conf.device,
            self.conf.machine,
            kind,
            cause,
            started,
        )
    }

    /// The host slept: nothing was witnessed from the last reading until now (research.md R7).
    async fn host_slept(&mut self, slept: i64, wall: i64, mono: i64) {
        let mut e = self.event(
            EventKind::Gap,
            Some(GapCause::ServerStopped),
            self.tracker.last_ok_wall().min(wall),
        );
        e.ended_ms = Some(wall);
        e.detail = format!("server host was asleep for {} s", slept / 1000);
        if let Err(err) = self.deps.writer.open_event(e).await {
            tracing::warn!(device = %self.conf.device, error = %err, "cannot record host sleep");
        }
        self.tracker.rebase(mono, wall);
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
                return self.on_error(err, false, mono).await;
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
        self.last_err = None;
        self.auth_retry_at = None;
        self.failing_since = None;
        self.wrong_seen = None;
        if self.account_ok != Some(true) {
            self.set_account_status(true, "plug accepted the credentials", wall)
                .await;
        }
        let actions = self.tracker.on_ok(Sample {
            mono_ms: mono,
            wall_ms: wall,
            relay_on: info.relay_on,
            on_time_s: info.on_time_s,
        });
        for a in actions {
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
                self.driver = None;
            }
            tracing::debug!(device = %self.conf.device, error = %e.detail(), "poll failed");
            if let TickError::Driver(DriverError::Auth) = e {
                self.auth_retry_at = Some(mono + AUTH_RETRY_MS);
                if self.account_ok != Some(false) {
                    let now = self.deps.clock.wall_ms();
                    self.set_account_status(false, "plug rejected the stored password", now)
                        .await;
                }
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
            TickError::WrongDevice(mac) => {
                if self.wrong_seen != Some(*mac) {
                    self.wrong_device(*mac).await;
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

    /// Another device answers at this address: recorded once per episode; nothing it reports is
    /// stored (US4-AS2).
    async fn wrong_device(&mut self, mac: Mac) {
        let now = self.deps.clock.wall_ms();
        let mut e = self.event(EventKind::WrongDevice, None, now);
        e.ended_ms = Some(now);
        e.detail = format!(
            "{mac} answered at {}",
            self.conf.ip.as_deref().unwrap_or("?")
        );
        match self.deps.writer.open_event(e).await {
            Ok(_) => self.wrong_seen = Some(mac),
            Err(err) => {
                tracing::warn!(device = %self.conf.device, error = %err, "cannot record wrong device")
            }
        }
    }

    /// Looks for the plug's MAC on the LAN (shared, rate-limited scan) and, when it is at another
    /// address, moves there: `last_ip`, a `device/address_change` audit entry (actor NULL) and an
    /// `address_changed` event in one transaction (US4-AS1).
    async fn rediscover(&mut self) {
        let Some(credentials) = self.conf.credentials.clone() else {
            return;
        };
        let Some(discoverer) = self.deps.registry.discoverer(&self.conf.driver) else {
            return;
        };
        let found = self
            .deps
            .rediscovery
            .find(
                &self.deps.clock,
                self.conf.shop,
                self.conf.account,
                discoverer.as_ref(),
                &credentials,
            )
            .await;
        let Some(new) = found
            .iter()
            .find(|f| f.mac == self.conf.mac)
            .map(|f| f.ip.clone())
        else {
            return;
        };
        if self.conf.ip.as_deref() == Some(new.as_str()) {
            return;
        }
        let old = self.conf.ip.clone();
        let now = self.deps.clock.wall_ms();
        let mut e = self.event(EventKind::AddressChanged, None, now);
        e.ended_ms = Some(now);
        e.detail = format!("{} → {new}", old.as_deref().unwrap_or("unknown"));
        let r: sqlx::Result<()> = async {
            let mut tx = self.deps.store.begin().await?;
            devices::set_last_ip(&mut tx, self.conf.device, &new).await?;
            audit::append(
                &mut tx,
                now,
                AuditWrite {
                    actor: None,
                    shop: Some(self.conf.shop),
                    entity: "device",
                    entity_id: self.conf.device.0,
                    action: "address_change",
                    data: json!({ "old": old, "new": new }),
                },
            )
            .await?;
            events::insert(&mut tx, &e).await?;
            tx.commit().await
        }
        .await;
        match r {
            Ok(()) => {
                tracing::info!(device = %self.conf.device, old = ?old, new = %new, "plug found at a new address");
                // The connection key changes with the address, so the next tick reconnects.
                self.conf.ip = Some(new);
                self.auth_retry_at = None;
                self.publish(|_| {});
            }
            Err(err) => {
                tracing::warn!(device = %self.conf.device, error = %err, "cannot store new address")
            }
        }
    }

    /// Carries out what the gap tracker decided.
    async fn apply(&mut self, a: Action) {
        let deps = self.deps.clone();
        let w = &deps.writer;
        match a {
            Action::OpenGap { started_ms } => {
                let (cause, detail) = self.diagnose().await;
                let mut e = self.event(EventKind::Gap, Some(cause), started_ms);
                e.detail = detail.clone();
                match w.open_event(e).await {
                    Ok(id) => self.gap = Some(OpenGap { id, cause, detail }),
                    Err(err) => {
                        tracing::warn!(device = %self.conf.device, error = %err, "cannot open gap");
                    }
                }
                self.publish(|l| {
                    l.state = PollState::Gap;
                    l.gap_cause = Some(cause.as_str());
                    l.since_ms = started_ms;
                });
            }
            Action::CloseGap {
                ended_ms,
                restarted,
            } => {
                let Some(g) = self.gap.take() else { return };
                let (cause, detail) = match restarted {
                    Some(r) => (
                        Some(GapCause::PlugRestarted.as_str()),
                        Some(format!(
                            "{r} (first diagnosed as {}: {})",
                            g.cause.as_str(),
                            g.detail
                        )),
                    ),
                    None => (None, None),
                };
                let _ = w
                    .close_event(CloseEvent {
                        id: g.id,
                        ended_ms,
                        cause,
                        detail,
                    })
                    .await;
            }
            Action::Restarted { at_ms, detail } => {
                let mut e = self.event(EventKind::PlugRestarted, None, at_ms);
                e.ended_ms = Some(at_ms);
                e.detail = detail;
                let _ = w.open_event(e).await;
            }
            Action::RelayOff { started_ms } => {
                let mut e = self.event(EventKind::RelayOff, None, started_ms);
                e.detail = "plug relay switched off".into();
                if let Ok(id) = w.open_event(e).await {
                    self.relay_off = Some(id);
                }
            }
            Action::RelayOn { ended_ms } => {
                if let Some(id) = self.relay_off.take() {
                    let _ = w
                        .close_event(CloseEvent {
                            id,
                            ended_ms,
                            cause: None,
                            detail: None,
                        })
                        .await;
                }
            }
        }
    }

    /// The cause of the failure that opened a gap (research.md R6).
    async fn diagnose(&mut self) -> (GapCause, String) {
        match self.last_err.as_ref() {
            Some(TickError::NoCredentials) => (
                GapCause::AuthFailed,
                "stored password cannot be decrypted; enter it again".into(),
            ),
            Some(TickError::Driver(DriverError::Auth)) => (
                GapCause::AuthFailed,
                "plug rejected the stored password; enter the new one".into(),
            ),
            Some(e @ (TickError::Driver(DriverError::Protocol(_)) | TickError::WrongDevice(_))) => {
                (GapCause::PlugError, e.detail())
            }
            Some(TickError::NoAddress | TickError::Driver(_)) | None => {
                let d = self.deps.netdiag.diagnose(self.conf.ip.as_deref()).await;
                (d.cause(), d.detail().to_string())
            }
        }
    }

    /// Moves the vendor account to `ok` or `needs_password` (FR-020), audited in the same
    /// transaction. Only the first poller to see a change writes it.
    async fn set_account_status(&mut self, ok: bool, reason: &str, now: i64) {
        let status = if ok {
            accounts::STATUS_OK
        } else {
            accounts::STATUS_NEEDS_PASSWORD
        };
        let r: sqlx::Result<bool> = async {
            let mut tx = self.deps.store.begin().await?;
            let changed =
                accounts::change_status(&mut tx, now, self.conf.account, status, reason).await?;
            tx.commit().await?;
            Ok(changed)
        }
        .await;
        match r {
            Ok(changed) => {
                if changed {
                    tracing::info!(account = %self.conf.account, status, "account status changed");
                }
                self.account_ok = Some(ok);
            }
            Err(e) => {
                tracing::warn!(account = %self.conf.account, error = %e, "cannot store account status");
            }
        }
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
