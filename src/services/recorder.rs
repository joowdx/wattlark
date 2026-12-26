//! The recorder: one poller per enabled meter (001 FR-016, constitution VI). Changes to a meter,
//! its machine or its account call [`Recorder::reload`]; a reconcile tick restarts pollers that
//! stopped and catches anything missed.

pub mod channels;
mod conf;
mod connection;
mod cycles;
mod first_reading;
pub mod heartbeat;
mod load;
pub mod minutes;
mod poller;
pub mod rediscovery;
pub mod rules;
mod witness;

use futures::future::join_all;
use laravel::str::Uuid;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;

pub use channels::SIGN_FROM_W;
pub use conf::{ChannelConf, Deps, MeterConf, POLL_MS, REQUEST_TIMEOUT, STOPPED_MIN_MS};
pub use heartbeat::Beat;

use crate::models::Meter;
use crate::services::SecretBox;
use crate::services::live_feed::LiveFeed;

struct Running {
    conf: watch::Sender<MeterConf>,
    task: JoinHandle<()>,
}

/// How long a poller that is stopped may finish its tick.
const FINISH: Duration = Duration::from_secs(2);

impl Running {
    /// Lets the poller finish what it saves; one that still waits for its meter is cut off.
    async fn end(self) {
        let Self { conf, mut task } = self;
        drop(conf);
        if timeout(FINISH, &mut task).await.is_err() {
            task.abort();
            let _ = task.await;
        }
    }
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
            r.end().await;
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
        let pollers: Vec<_> = self.lock().drain().map(|(_, r)| r.end()).collect();
        join_all(pollers).await;
        let run = self.lock_run().take();
        if let Some((id, task)) = run {
            task.abort();
            let _ = task.await;
            if let Err(e) = heartbeat::heartbeat(id, self.deps.clock.wall_ms(), 0).await {
                tracing::warn!(error = %e, "final heartbeat not written");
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
