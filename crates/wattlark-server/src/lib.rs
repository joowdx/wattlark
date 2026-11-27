//! Wattlark shop server: plug recorder, witness events and the owner API.

use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use axum::Router;
use sqlx::Row;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use wattlark_core::audit::Verify;
use wattlark_drivers::DriverRegistry;

pub mod api;
pub mod auth;
pub mod clock;
pub mod config;
pub mod netdiag;
pub mod poller;
pub mod rediscovery;
pub mod retention;
pub mod secrets;
pub mod state;
pub mod store;
pub mod supervisor;
pub mod time;
pub mod ui;
pub mod writer;

use api::{AppInner, AppState};
use config::{Config, ConfigError, InstanceLock};
use secrets::{KeyError, MasterKey};
use store::Store;
use time::SharedClock;

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Key(#[from] KeyError),
    #[error("database: {0}")]
    Store(#[from] sqlx::Error),
    #[error("cannot create data directory {0}: {1}")]
    DataDir(String, std::io::Error),
}

pub struct BuildOptions {
    pub config: Config,
    pub clock: SharedClock,
    pub registry: DriverRegistry,
    /// Diagnoses network-level poll failures ([`netdiag::OsNetDiag::system`] in production).
    pub netdiag: Arc<dyn netdiag::NetDiag>,
    /// How long the writer gathers readings per transaction (1 s in production).
    pub writer_window: Duration,
    /// Free disk space for the storage warning ([`retention::DiskFreeSpace`] in production).
    pub free_space: Arc<dyn retention::FreeSpace>,
}

/// A started server core: database open, writer running. Serve it with [`serve`].
pub struct App {
    pub state: AppState,
    pub config: Config,
    tasks: Vec<JoinHandle<()>>,
    run: clock::Run,
    _lock: InstanceLock,
}

impl App {
    pub async fn build(opts: BuildOptions) -> Result<Self, StartError> {
        let data_dir = opts.config.data_dir();
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| StartError::DataDir(data_dir.display().to_string(), e))?;
        let lock = InstanceLock::acquire(&data_dir)?;
        let (key, created) = MasterKey::load_or_create(&opts.config.key_path)?;
        if created {
            tracing::info!(path = %opts.config.key_path.display(), "created master key");
        }
        let store = Store::open(&opts.config.db_path).await?;

        let audit_ok = match store::audit::verify(store.reader()).await? {
            Verify::Ok { entries } => {
                tracing::info!(entries, "audit chain verified");
                true
            }
            Verify::Broken { first_bad_seq } => {
                tracing::error!(
                    first_bad_seq,
                    "AUDIT CHAIN BROKEN: configuration changes are refused until this is resolved"
                );
                false
            }
        };
        let owners: i64 = sqlx::query("SELECT count(*) AS n FROM users")
            .fetch_one(store.reader())
            .await?
            .get("n");

        let run = clock::recover(&store, &opts.clock).await?;
        let beat = clock::Beat::default();
        let heartbeat_task = run.spawn_heartbeat(store.clone(), opts.clock.clone(), beat.clone());
        let (writer, writer_task) = writer::spawn(store.clone(), opts.writer_window);
        let retention_task = retention::spawn(store.clone(), opts.clock.clone());
        let storage = retention::StorageCache::default();
        let storage_task = retention::spawn_storage_watch(
            store.clone(),
            opts.clock.clone(),
            opts.free_space.clone(),
            storage.clone(),
        );
        let (owner_ready, _) = watch::channel(owners > 0);
        let supervisor = supervisor::Supervisor::new(poller::Deps {
            store: store.clone(),
            clock: opts.clock.clone(),
            key: key.clone(),
            registry: opts.registry.clone(),
            writer: writer.clone(),
            live: Default::default(),
            netdiag: opts.netdiag,
            rediscovery: Default::default(),
        });
        supervisor.start_all().await?;
        let state = AppState(Arc::new(AppInner {
            store,
            clock: opts.clock,
            key,
            registry: opts.registry,
            writer,
            limiter: Default::default(),
            owner_ready,
            audit_ok: AtomicBool::new(audit_ok),
            supervisor,
            scans: Default::default(),
            beat,
            free_space: opts.free_space,
            storage,
        }));
        Ok(Self {
            state,
            config: opts.config,
            tasks: vec![writer_task, heartbeat_task, retention_task, storage_task],
            run,
            _lock: lock,
        })
    }

    /// The API under `/api` and the owner screens beside it (005).
    pub fn router(&self) -> Router {
        api::router(self.state.clone()).merge(ui::router(self.state.clone()))
    }

    /// Flushes pending writes and stops background tasks.
    pub async fn shutdown(self) {
        self.state.supervisor.stop_all();
        let _ = self.state.writer.flush().await;
        for t in &self.tasks {
            t.abort();
        }
        self.run.finish(&self.state.store, &self.state.clock).await;
        self.state.store.close().await;
    }
}

/// Serves the API. With no owner yet, only `127.0.0.1:<port>` is bound; once an owner exists the
/// server also (or instead, when the bind address is a wildcard on the same port) listens on
/// `WATTLARK_BIND` (research.md R9).
pub async fn serve(
    app: &App,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let bind = app.config.bind;
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, bind.port()));
    let wildcard_same_port = bind.ip().is_unspecified();
    let (stop_tx, stop_rx) = watch::channel(false);
    tokio::spawn(async move {
        shutdown.await;
        let _ = stop_tx.send(true);
    });

    let mut owner = app.state.owner_ready.subscribe();
    let mut tasks = Vec::new();
    let has_owner = *owner.borrow();

    // The loopback-only listener, needed until an owner exists (or always, for a specific bind).
    let (lo_stop_tx, lo_stop_rx) = watch::channel(false);
    if !(has_owner && wildcard_same_port) {
        let l = TcpListener::bind(loopback).await?;
        tracing::info!(%loopback, "listening");
        tasks.push(spawn_listener(
            l,
            app.router(),
            [stop_rx.clone(), lo_stop_rx],
        ));
    }
    if !has_owner {
        tracing::info!("no owner yet: POST /api/setup from this machine");
        let mut stop = stop_rx.clone();
        tokio::select! {
            _ = owner.wait_for(|v| *v) => {}
            _ = stop.wait_for(|v| *v) => {}
        }
    }
    // `WATTLARK_BIND=127.0.0.1:<port>` is the loopback listener itself: nothing more to bind.
    if !*stop_rx.borrow() && bind != loopback {
        if wildcard_same_port {
            let _ = lo_stop_tx.send(true);
            // Let the loopback listener release the port.
            for t in tasks.drain(..) {
                let _ = t.await;
            }
        }
        let l = TcpListener::bind(bind).await?;
        tracing::info!(%bind, "listening");
        // Only the process shutdown stops this listener. (A second receiver whose sender was
        // dropped would end `wait_for` at once and stop the listener right after binding.)
        tasks.push(spawn_listener(
            l,
            app.router(),
            [stop_rx.clone(), stop_rx.clone()],
        ));
    }
    for t in tasks {
        let _ = t.await;
    }
    Ok(())
}

fn spawn_listener(
    listener: TcpListener,
    router: Router,
    stops: [watch::Receiver<bool>; 2],
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let [mut a, mut b] = stops;
        let svc = router.into_make_service_with_connect_info::<SocketAddr>();
        let r = axum::serve(listener, svc)
            .with_graceful_shutdown(async move {
                tokio::select! {
                    _ = a.wait_for(|v| *v) => {}
                    _ = b.wait_for(|v| *v) => {}
                }
            })
            .await;
        if let Err(e) = r {
            tracing::error!(error = %e, "listener stopped");
        }
    })
}
