//! What a poller records about losses of metering (001 US2): gaps with a diagnosed cause, relay
//! switch-offs, meter restarts, host sleep, another device at the meter's address, and the move to
//! a new address found by a LAN scan (US4).

use laravel::model::create;
use laravel::str::Uuid;

use super::conf::TickError;
use super::poller::{OpenGap, Poller};
use super::rules::Action;
use crate::actions::accounts;
use crate::actions::meters;
use crate::models::{AccountStatus, Closing, Event, EventKind, GapCause};
use crate::services::live_feed::PollState;
use crate::services::plug_driver::DriverError;
use crate::support::Mac;

impl Poller {
    /// Stores a witness event for this meter and returns its id.
    async fn record(
        &self,
        kind: EventKind,
        cause: Option<GapCause>,
        started_ms: i64,
        ended_ms: Option<i64>,
        detail: String,
    ) -> Option<Uuid> {
        let at = self.conf.at;
        let event = create!(Event {
            shop_id: at.shop,
            meter_id: Some(at.meter),
            channel_id: (kind == EventKind::RelayOff).then_some(at.channel),
            machine_id: at.machine,
            kind,
            cause,
            started_ms,
            ended_ms,
            detail,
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

    async fn close(&self, id: Uuid, ended_ms: i64, with: Closing) {
        if let Err(e) = Event::close(id, ended_ms, with).await {
            tracing::warn!(meter = %self.conf.at.meter, error = %e, "cannot close event");
        }
    }

    /// The host slept: nothing was witnessed from the last reading until now (001 research R7).
    pub(super) async fn host_slept(&mut self, slept: i64, wall: i64, mono: i64) {
        let started = self.tracker.last_ok_wall().min(wall);
        let detail = format!("server host was asleep for {} s", slept / 1000);
        let cause = Some(GapCause::ServerStopped);
        self.record(EventKind::Gap, cause, started, Some(wall), detail)
            .await;
        self.tracker.rebase(mono, wall);
    }

    /// Another device answers at this address: recorded once per episode; nothing it reports is
    /// stored (US4-AS2).
    pub(super) async fn wrong_meter(&mut self, mac: Mac) {
        let now = self.deps.clock.wall_ms();
        let detail = format!(
            "{mac} answered at {}",
            self.conf.ip.as_deref().unwrap_or("?")
        );
        if self
            .record(EventKind::WrongMeter, None, now, Some(now), detail)
            .await
            .is_some()
        {
            self.wrong_seen = Some(mac);
        }
    }

    /// Looks for the meter's MAC on the LAN (shared, rate-limited scan) and moves to the address
    /// it answers at (US4-AS1).
    pub(super) async fn rediscover(&mut self) {
        let (Some(credentials), Some(account)) = (self.conf.credentials.clone(), self.conf.account)
        else {
            return;
        };
        let Some(scanner) = self
            .deps
            .drivers
            .driver(&self.conf.driver)
            .and_then(|d| self.deps.drivers.scanner(d.vendor()))
        else {
            return;
        };
        let shop = self.conf.at.shop;
        let found = self
            .deps
            .rediscovery
            .find(
                &self.deps.clock,
                shop,
                account,
                scanner.as_ref(),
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
                self.publish(|_| {});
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
                let id = self
                    .record(
                        EventKind::Gap,
                        Some(cause),
                        started_ms,
                        None,
                        detail.clone(),
                    )
                    .await;
                self.gap = id.map(|id| OpenGap { id, cause, detail });
                self.publish(|l| {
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
                self.close(g.id, ended_ms, with).await;
            }
            Action::Restarted { at_ms, detail } => {
                self.record(EventKind::MeterRestarted, None, at_ms, Some(at_ms), detail)
                    .await;
            }
            Action::RelayOff { started_ms } => {
                let detail = "meter relay switched off".to_owned();
                self.relay_off = self
                    .record(EventKind::RelayOff, None, started_ms, None, detail)
                    .await;
            }
            Action::RelayOn { ended_ms } => {
                if let Some(id) = self.relay_off.take() {
                    self.close(id, ended_ms, Closing::default()).await;
                }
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
            Some(e @ (TickError::Driver(DriverError::Protocol(_)) | TickError::WrongMeter(_))) => {
                (GapCause::MeterError, e.detail())
            }
            Some(TickError::NoAddress | TickError::Driver(_)) | None => {
                let d = self.deps.net_diag.diagnose(self.conf.ip.as_deref()).await;
                (d.cause(), d.detail().to_string())
            }
        }
    }

    /// Moves the vendor account to `ok` or `needs_password` (FR-020) unless this poller already
    /// saw it there. Only the first poller to see a change writes it.
    pub(super) async fn set_account_status(&mut self, ok: bool, reason: &str) {
        let Some(account) = self.conf.account.filter(|_| self.account_ok != Some(ok)) else {
            return;
        };
        let status = if ok {
            AccountStatus::Ok
        } else {
            AccountStatus::NeedsPassword
        };
        match accounts::change_status(account, status, reason).await {
            Ok(changed) => {
                if changed {
                    tracing::info!(
                        %account,
                        ?status,
                        "account status changed"
                    );
                }
                self.account_ok = Some(ok);
            }
            Err(e) => {
                tracing::warn!(%account, error = %e, "cannot store account status")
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
