//! What a poller records about losses of a whole meter (001 US2): gaps with a diagnosed cause,
//! restarts, host sleep, another device at the meter's address, and the move to
//! a new address found by a LAN scan (US4).

use laravel::model::create;
use laravel::str::Uuid;

use super::conf::TickError;
use super::poller::{OpenGap, Poller};
use super::rules::Action;
use crate::actions::meters::{self, MeterRef};
use crate::actions::{accounts, meter_passwords};
use crate::models::{AccountStatus, Closing, Event, EventKind, GapCause, PasswordStatus};
use crate::services::live_feed::PollState;
use crate::services::meter_driver::DriverError;
use crate::support::Mac;

/// An event to store about a loss of metering.
pub(super) struct Loss {
    kind: EventKind,
    cause: Option<GapCause>,
    pub started_ms: i64,
    ended_ms: Option<i64>,
    detail: String,
}

impl Loss {
    pub(super) fn open(
        kind: EventKind,
        cause: Option<GapCause>,
        started_ms: i64,
        detail: String,
    ) -> Self {
        Self {
            kind,
            cause,
            started_ms,
            ended_ms: None,
            detail,
        }
    }

    fn at(kind: EventKind, ms: i64, detail: String) -> Self {
        Self::open(kind, None, ms, detail).until(ms)
    }

    fn until(self, ended_ms: i64) -> Self {
        Self {
            ended_ms: Some(ended_ms),
            ..self
        }
    }
}

/// Stores a witness event of a meter, or of one of its channels, and returns its id.
pub(super) async fn record(at: MeterRef, channel: Option<Uuid>, loss: Loss) -> Option<Uuid> {
    let kind = loss.kind;
    let event = create!(Event {
        shop_id: at.shop,
        meter_id: Some(at.meter),
        channel_id: channel,
        machine_id: at.machine,
        kind,
        cause: loss.cause,
        started_ms: loss.started_ms,
        ended_ms: loss.ended_ms,
        detail: loss.detail,
        actor_user_id: None,
    })
    .await;
    match event {
        Ok(e) => Some(e.id),
        Err(e) => {
            tracing::warn!(meter = %at.meter, ?kind, error = %e, "cannot record event");
            None
        }
    }
}

pub(super) async fn close(id: Uuid, ended_ms: i64, with: Closing) {
    if let Err(e) = Event::close(id, ended_ms, with).await {
        tracing::warn!(event = %id, error = %e, "cannot close event");
    }
}

impl Poller {
    /// The host slept: nothing was witnessed from the last reading until now (001 research R7).
    pub(super) async fn host_slept(&mut self, slept: i64, wall: i64, mono: i64) {
        let started = self.tracker.last_ok_wall().min(wall);
        let detail = format!("server host was asleep for {} s", slept / 1000);
        let cause = Some(GapCause::ServerStopped);
        let loss = Loss::open(EventKind::Gap, cause, started, detail).until(wall);
        record(self.conf.at, None, loss).await;
        self.tracker.rebase(mono, wall);
        for channel in &mut self.channels {
            channel.tracker.rebase(mono, wall);
        }
    }

    /// Another device answers at this address: recorded once per episode; nothing it reports is
    /// stored (US4-AS2).
    pub(super) async fn wrong_meter(&mut self, mac: Mac) {
        let now = self.deps.clock.wall_ms();
        let detail = format!(
            "{mac} answered at {}",
            self.conf.ip.as_deref().unwrap_or("?")
        );
        let loss = Loss::at(EventKind::WrongMeter, now, detail);
        if record(self.conf.at, None, loss).await.is_some() {
            self.wrong_seen = Some(mac);
        }
    }

    /// Looks for the meter's MAC on the LAN (shared, rate-limited scan) and moves to the address
    /// it answers at (US4-AS1).
    pub(super) async fn rediscover(&mut self) {
        let Some(finder) = self.deps.drivers.finder(&self.conf.driver) else {
            return;
        };
        let shop = self.conf.at.shop;
        let found = self
            .deps
            .rediscovery
            .find(
                &self.deps.clock,
                shop,
                &self.deps.drivers,
                finder.as_ref(),
                self.conf.ip.as_deref(),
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
        match meters::move_address(self.conf.at, old.as_deref(), &new, now).await {
            Ok(()) => {
                tracing::info!(
                    meter = %self.conf.at.meter,
                    ?old,
                    new,
                    "meter found at a new address"
                );
                // The connection key changes with the address, so the next tick reconnects.
                self.conf.ip = Some(new);
                self.auth_retry_at = None;
                self.publish_all(|_| {});
            }
            Err(e) => {
                tracing::warn!(meter = %self.conf.at.meter, error = %e, "cannot store new address")
            }
        }
    }

    /// Carries out what the gap tracker decided.
    pub(super) async fn apply(&mut self, action: Action) {
        match action {
            Action::OpenGap { started_ms } => {
                let (cause, detail) = self.diagnose().await;
                let loss = Loss::open(EventKind::Gap, Some(cause), started_ms, detail.clone());
                let id = record(self.conf.at, None, loss).await;
                self.gap = id.map(|id| OpenGap { id, cause, detail });
                self.publish_all(|l| {
                    l.state = PollState::Gap;
                    l.gap_cause = Some(cause);
                    l.since_ms = started_ms;
                });
            }
            Action::CloseGap {
                ended_ms,
                restarted,
            } => {
                let Some(g) = self.gap.take() else { return };
                let with = match restarted {
                    Some(r) => Closing {
                        cause: Some(GapCause::MeterRestarted),
                        detail: Some(format!(
                            "{r} (first diagnosed as {}: {})",
                            cause_name(g.cause),
                            g.detail
                        )),
                    },
                    None => Closing::default(),
                };
                close(g.id, ended_ms, with).await;
            }
            Action::Restarted { at_ms, detail } => {
                let loss = Loss::at(EventKind::MeterRestarted, at_ms, detail);
                record(self.conf.at, None, loss).await;
            }
        }
    }

    /// The cause of the failure that opened a gap (001 research R6).
    async fn diagnose(&mut self) -> (GapCause, String) {
        match self.last_err.as_ref() {
            Some(TickError::NoCredentials) => (
                GapCause::AuthFailed,
                "stored password cannot be decrypted; enter it again".into(),
            ),
            Some(TickError::Driver(DriverError::Auth)) => (
                GapCause::AuthFailed,
                "meter rejected the stored password; enter the new one".into(),
            ),
            Some(TickError::Driver(DriverError::Locked)) => (
                GapCause::AuthFailed,
                "meter is locked after wrong passwords; it is tried again later".into(),
            ),
            Some(e @ (TickError::Driver(DriverError::Protocol(_)) | TickError::WrongMeter(_))) => {
                (GapCause::MeterError, e.detail())
            }
            Some(TickError::NoAddress | TickError::Driver(_)) | None => {
                let d = self.deps.net_diag.diagnose(self.conf.ip.as_deref()).await;
                (d.cause(), d.detail().to_string())
            }
        }
    }

    /// Marks the login, or the meter's own password, as taken or refused (FR-020) unless this
    /// poller already saw it so. Only the first poller to see a change writes it.
    pub(super) async fn set_sign_in(&mut self, ok: bool, reason: &str) {
        if self.sign_in_ok == Some(ok) {
            return;
        }
        let meter = self.conf.at.meter;
        let changed = match (self.conf.account, ok) {
            (Some(account), true) => {
                accounts::change_status(account, AccountStatus::Ok, reason).await
            }
            (Some(account), false) => {
                accounts::change_status(account, AccountStatus::NeedsPassword, reason).await
            }
            (None, true) => meter_passwords::change_status(meter, PasswordStatus::Ok, reason).await,
            (None, false) => {
                meter_passwords::change_status(meter, PasswordStatus::NeedsPassword, reason).await
            }
        };
        match changed {
            Ok(changed) => {
                if changed {
                    tracing::info!(%meter, ok, "sign-in status changed");
                }
                self.sign_in_ok = Some(ok);
            }
            Err(e) => tracing::warn!(%meter, error = %e, "cannot store sign-in status"),
        }
    }

    /// Whether anyone may read and switch the meter, as it answers now (022 US3).
    pub(super) async fn follow_open(&mut self, open: bool) {
        if self.conf.open == open {
            return;
        }
        match meter_passwords::set_open(self.conf.at.meter, open).await {
            Ok(()) => self.conf.open = open,
            Err(e) => {
                tracing::warn!(meter = %self.conf.at.meter, error = %e, "cannot store that it is open")
            }
        }
    }
}

fn cause_name(c: GapCause) -> String {
    serde_json::to_value(c)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}
