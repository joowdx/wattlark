//! The recorder: one poller per enabled meter (001 FR-016, constitution VI). Changes to a meter,
//! its machine or its account call [`Recorder::reload`]; a reconcile tick restarts pollers that
//! stopped and catches anything missed.

mod conf;
mod cycles;
pub mod heartbeat;
pub mod minutes;
mod poller;
pub mod rediscovery;
pub mod rules;
mod witness;

use laravel::str::Uuid;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::watch;
use tokio::task::JoinHandle;

pub use conf::{AUTH_RETRY_MS, Deps, MeterConf, POLL_MS, REQUEST_TIMEOUT, STOPPED_MIN_MS};
pub use heartbeat::Beat;

use crate::actions::accounts;
use crate::actions::meters::MeterRef;
use crate::models::{Account, AccountStatus, Fitting, Machine, Meter, MeterChannel, Shop};
use crate::services::SecretBox;
use crate::services::live_feed::LiveFeed;
use crate::services::plug_driver::Credentials;

struct Running {
    conf: watch::Sender<MeterConf>,
    task: JoinHandle<()>,
}

/// The current server run id and its heartbeat task.
type ServerRunTask = (Uuid, JoinHandle<()>);

#[derive(Clone)]
pub struct Recorder {
    deps: Arc<Deps>,
    secrets: SecretBox,
    running: Arc<Mutex<HashMap<Uuid, Running>>>,
    /// Serialises reloads so an older configuration can never overwrite a newer one.
    reloading: Arc<tokio::sync::Mutex<()>>,
    beat: Beat,
    run: Arc<Mutex<Option<ServerRunTask>>>,
}

impl Recorder {
    pub fn new(deps: Deps, secrets: SecretBox) -> Self {
        Self {
            deps: Arc::new(deps),
            secrets,
            running: Default::default(),
            reloading: Default::default(),
            beat: Beat::default(),
            run: Default::default(),
        }
    }

    pub fn live(&self) -> &LiveFeed {
        &self.deps.live
    }

    pub fn beat(&self) -> &Beat {
        &self.beat
    }

    /// The recorder tick: starts the recorder when it is not running (first tick, or after
    /// `stop_all`), otherwise keeps one poller per enabled meter.
    pub async fn tick(&self) -> laravel::Result<()> {
        let running = self
            .lock_run()
            .as_ref()
            .is_some_and(|(_, t)| !t.is_finished());
        if running {
            self.reconcile().await
        } else {
            self.start().await
        }
    }

    /// Server start: recovers from the last run, starts the heartbeat and every poller.
    pub async fn start(&self) -> laravel::Result<()> {
        let run = heartbeat::recover(&self.deps.clock).await?;
        self.deps.live.set_run_start(run.started_ms);
        let task = heartbeat::spawn(run.id, self.deps.clock.clone(), self.beat.clone());
        if let Some((_, old)) = self.lock_run().replace((run.id, task)) {
            old.abort();
        }
        self.reconcile().await
    }

    /// Starts a poller for each enabled meter that has none (or whose poller ended) and stops the
    /// pollers of meters that are no longer enabled.
    pub async fn reconcile(&self) -> laravel::Result<()> {
        let enabled: Vec<Uuid> = Meter::query()
            .filter(Meter::enabled.eq(true))
            .get()
            .await?
            .into_iter()
            .map(|p| p.id)
            .collect();
        let (dead, gone): (Vec<Uuid>, Vec<Uuid>) = {
            let running = self.lock();
            let dead = enabled
                .iter()
                .copied()
                .filter(|id| running.get(id).is_none_or(|r| r.task.is_finished()))
                .collect();
            let gone = running
                .keys()
                .copied()
                .filter(|id| !enabled.contains(id))
                .collect();
            (dead, gone)
        };
        for id in dead {
            self.reload(id).await?;
        }
        for id in gone {
            self.stop(id).await;
        }
        Ok(())
    }

    /// Re-reads the meter's configuration and starts, updates or stops its poller.
    pub async fn reload(&self, meter: Uuid) -> laravel::Result<()> {
        let _serial = self.reloading.lock().await;
        let conf = self.load(meter).await?;
        let mut running = self.lock();
        match conf {
            Some(conf) => match running.get(&meter) {
                Some(r) if !r.task.is_finished() => {
                    r.conf.send_replace(conf);
                }
                _ => {
                    let (tx, rx) = watch::channel(conf);
                    let task = laravel::task::spawn(poller::run(self.deps.clone(), rx));
                    running.insert(meter, Running { conf: tx, task });
                }
            },
            None => {
                if let Some(r) = running.remove(&meter) {
                    r.task.abort();
                }
                self.deps.live.remove(meter);
            }
        }
        Ok(())
    }

    pub async fn reload_account(&self, account: Uuid) -> laravel::Result<()> {
        for meter in Meter::query()
            .filter(Meter::account_id.eq(Some(account)))
            .get()
            .await?
        {
            self.reload(meter.id).await?;
        }
        Ok(())
    }

    /// Stops a meter's poller and waits until it has stopped, so nothing it was doing can still
    /// reach the database.
    pub async fn stop(&self, meter: Uuid) {
        let _serial = self.reloading.lock().await;
        let r = self.lock().remove(&meter);
        if let Some(r) = r {
            r.task.abort();
            let _ = r.task.await;
        }
        self.deps.live.remove(meter);
    }

    /// Meters with a running poller.
    pub fn running(&self) -> Vec<Uuid> {
        self.lock().keys().copied().collect()
    }

    /// Shutdown: stops every poller and the heartbeat, then writes a last heartbeat so the next
    /// start knows when this run ended.
    pub async fn stop_all(&self) {
        let tasks: Vec<_> = self.lock().drain().map(|(_, r)| r.task).collect();
        for t in tasks {
            t.abort();
            let _ = t.await;
        }
        let run = self.lock_run().take();
        if let Some((id, task)) = run {
            task.abort();
            let _ = task.await;
            if let Err(e) = heartbeat::heartbeat(id, self.deps.clock.wall_ms(), 0).await {
                tracing::warn!(error = %e, "final heartbeat not written");
            }
        }
    }

    /// The poller configuration, or None when the meter is disabled or unknown.
    async fn load(&self, id: Uuid) -> laravel::Result<Option<MeterConf>> {
        let Some(meter) = Meter::find(id).await? else {
            return Ok(None);
        };
        if !meter.enabled {
            return Ok(None);
        }
        let threshold_s = Shop::find(meter.shop_id)
            .await?
            .map_or(0, |s| s.gap_threshold_s);
        // One channel a meter until the recorder reads them all (022 T016).
        let Some(channel) = MeterChannel::of(id).await?.into_iter().next() else {
            return Ok(None);
        };
        let machine = Fitting::open_for_channel(channel.id)
            .await?
            .map(|a| a.machine_id);
        let profile = match machine {
            Some(m) => Machine::find(m).await?.map(|m| m.profile_id),
            None => None,
        };
        let account = match meter.account_id {
            Some(account) => Account::find(account).await?,
            None => None,
        };
        let credentials = match account {
            Some(a) => self.credentials(a).await?,
            None => None,
        };
        Ok(Some(MeterConf {
            at: MeterRef {
                meter: id,
                channel: channel.id,
                shop: meter.shop_id,
                machine,
            },
            mac: meter.mac.parse().expect("the store keeps canonical MACs"),
            driver: meter.driver,
            account: meter.account_id,
            ip: meter.last_ip,
            credentials,
            gap_threshold_ms: threshold_s * 1000,
            profile,
        }))
    }

    /// The account's login, or None when its password cannot be opened with this master key
    /// (the ciphertext stays; the owner enters the password again).
    async fn credentials(&self, a: Account) -> laravel::Result<Option<Credentials>> {
        match self.secrets.open(a.id, &a.password_ct, &a.password_nonce) {
            Ok(password) => Ok(Some(Credentials {
                username: a.username,
                password,
            })),
            Err(_) => {
                let reason = "stored password cannot be decrypted with this master key";
                tracing::warn!(account = %a.id, reason);
                accounts::change_status(a.id, AccountStatus::NeedsPassword, reason).await?;
                Ok(None)
            }
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, Running>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock_run(&self) -> MutexGuard<'_, Option<ServerRunTask>> {
        self.run.lock().unwrap_or_else(|e| e.into_inner())
    }
}
