//! Starts, updates and stops one poller per enabled device (FR-016). Configuration changes
//! (register, reassign, password change, enable/disable) call [`Supervisor::reload`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use sqlx::Row;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use wattlark_core::{AccountId, DeviceId, Mac, MachineId, ShopId};
use wattlark_drivers::Credentials;

use crate::poller::{self, Deps, DeviceConf};
use crate::state::LiveState;
use crate::store::{accounts, devices};

struct Running {
    conf: watch::Sender<DeviceConf>,
    task: JoinHandle<()>,
}

#[derive(Clone)]
pub struct Supervisor {
    deps: Arc<Deps>,
    running: Arc<Mutex<HashMap<DeviceId, Running>>>,
    /// Serialises reloads so an older configuration can never overwrite a newer one.
    reloading: Arc<tokio::sync::Mutex<()>>,
}

impl Supervisor {
    pub fn new(deps: Deps) -> Self {
        Self {
            deps: Arc::new(deps),
            running: Default::default(),
            reloading: Default::default(),
        }
    }

    pub fn live(&self) -> &LiveState {
        &self.deps.live
    }

    /// Starts pollers for every enabled device (server start, US1-AS3).
    pub async fn start_all(&self) -> sqlx::Result<()> {
        for id in devices::enabled_ids(self.deps.store.reader()).await? {
            self.reload(id).await?;
        }
        Ok(())
    }

    /// Re-reads the device's configuration and starts, updates or stops its poller.
    pub async fn reload(&self, id: DeviceId) -> sqlx::Result<()> {
        let _serial = self.reloading.lock().await;
        let conf = self.load(id).await?;
        let mut running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        match conf {
            Some(conf) => match running.get(&id) {
                Some(r) if !r.task.is_finished() => {
                    r.conf.send_replace(conf);
                }
                _ => {
                    let (tx, rx) = watch::channel(conf);
                    let task = tokio::spawn(poller::run(self.deps.clone(), rx));
                    running.insert(id, Running { conf: tx, task });
                }
            },
            None => {
                if let Some(r) = running.remove(&id) {
                    r.task.abort();
                }
                self.deps.live.remove(id);
            }
        }
        Ok(())
    }

    /// Stops a device's poller and waits until it has stopped, so nothing it was doing can
    /// still reach the database.
    pub async fn stop(&self, id: DeviceId) {
        let _serial = self.reloading.lock().await;
        let r = self
            .running
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id);
        if let Some(r) = r {
            r.task.abort();
            let _ = r.task.await;
        }
        self.deps.live.remove(id);
    }

    pub async fn reload_account(&self, account: AccountId) -> sqlx::Result<()> {
        for id in devices::ids_for_account(self.deps.store.reader(), account).await? {
            self.reload(id).await?;
        }
        Ok(())
    }

    /// Devices with a running poller.
    pub fn running(&self) -> Vec<DeviceId> {
        self.running
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .keys()
            .copied()
            .collect()
    }

    pub fn stop_all(&self) {
        for (_, r) in self
            .running
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain()
        {
            r.task.abort();
        }
    }

    /// The poller configuration, or None when the device is disabled or unknown.
    async fn load(&self, id: DeviceId) -> sqlx::Result<Option<DeviceConf>> {
        let pool = self.deps.store.reader();
        let Some(r) = sqlx::query(
            "SELECT d.shop_id, d.mac, d.driver, d.account_id, d.model, d.last_ip, d.enabled,
                    s.gap_threshold_s, md.machine_id
             FROM devices d JOIN shops s ON s.id = d.shop_id
             LEFT JOIN machine_devices md ON md.device_id = d.id AND md.to_ms IS NULL
             WHERE d.id = ?",
        )
        .bind(id.0)
        .fetch_optional(pool)
        .await?
        else {
            return Ok(None);
        };
        if !r.get::<bool, _>("enabled") {
            return Ok(None);
        }
        let account = AccountId(r.get("account_id"));
        let credentials = match accounts::credentials(pool, &self.deps.key, account).await? {
            Some((login, Ok(password))) => Some(Credentials { login, password }),
            Some((_, Err(_))) => {
                // T050: the ciphertext stays as it is; the owner re-enters the password.
                tracing::warn!(%account, "stored password cannot be decrypted with this master key");
                let now = self.deps.clock.wall_ms();
                let mut tx = self.deps.store.begin().await?;
                accounts::change_status(
                    &mut tx,
                    now,
                    account,
                    accounts::STATUS_NEEDS_PASSWORD,
                    "stored password cannot be decrypted with this master key",
                )
                .await?;
                tx.commit().await?;
                None
            }
            None => None,
        };
        let mac: String = r.get("mac");
        Ok(Some(DeviceConf {
            device: id,
            shop: ShopId(r.get("shop_id")),
            machine: r.get::<Option<i64>, _>("machine_id").map(MachineId),
            mac: mac.parse::<Mac>().expect("schema stores canonical MACs"),
            driver: r.get("driver"),
            account,
            model_known: r.get::<Option<String>, _>("model").is_some(),
            ip: r.get("last_ip"),
            credentials,
            gap_threshold_ms: r.get::<i64, _>("gap_threshold_s") * 1000,
        }))
    }
}
