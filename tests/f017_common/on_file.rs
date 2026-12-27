//! The shop's computer: a folder with a database file, the master key and the certificate, and the
//! program started on it, as often as a test wants.
#![allow(dead_code)]

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use app::actions::rebuild::Places;
use app::actions::server_runs;
use app::models::{ApplianceProfile, ChainStatus};
use app::services::{AuditGate, SecretBox};
use app::support::now_ms;
use app::support::tls_front::TlsFront;
use laravel::testing::prelude::*;
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub const PROGRAM: &str = env!("CARGO_BIN_EXE_wattlark");

pub struct Computer(TempDir);

/// The program while it serves the shop. Tablets reach it at `address`.
pub struct Running {
    pub app: Application,
    pub address: SocketAddr,
    pub fingerprint: String,
    front: TlsFront,
    serving: JoinHandle<()>,
}

impl Computer {
    /// With the tables and nothing in them.
    pub(crate) fn new() -> Self {
        static EMPTY: OnceLock<Vec<u8>> = OnceLock::new();
        let computer = Self(tempfile::tempdir().unwrap());
        let empty = EMPTY.get_or_init(|| {
            computer.migrate();
            std::fs::read(computer.database()).unwrap()
        });
        std::fs::write(computer.database(), empty).unwrap();
        computer
    }

    pub fn data(&self) -> &Path {
        self.0.path()
    }

    pub fn database(&self) -> PathBuf {
        self.data().join("wattlark.db")
    }

    /// Where a rebuild finds everything, and the program it makes the tables with.
    pub fn places(&self) -> Places {
        Places {
            database: self.database(),
            key: self.data().join("master.key"),
            identity: self.data().join("tls"),
            photos: ["receipt-photos", "service-photos"]
                .map(|name| self.data().join(name))
                .into(),
            data: self.data().to_owned(),
            lock: self.data().join("wattlark.lock"),
            program: PROGRAM.into(),
        }
    }

    fn url(&self) -> String {
        format!("sqlite://{}?mode=rwc", self.database().display())
    }

    /// What a new version of the program does to the tables first.
    pub fn migrate(&self) {
        let mut migrate = self.command(PROGRAM);
        let out = migrate.args(["migrate", "--force"]).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// `program` as it is started on this computer.
    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.envs(self.envs());
        command
    }

    fn envs(&self) -> [(&'static str, String); 6] {
        let file = |name: &str| self.data().join(name).to_str().unwrap().to_owned();
        [
            ("SESSION_DRIVER", "memory".to_owned()),
            ("CACHE_STORE", "memory".to_owned()),
            ("DATABASE_URL", self.url()),
            ("WATTLARK_DATA", self.data().to_str().unwrap().to_owned()),
            ("WATTLARK_KEY", file("master.key")),
            ("WATTLARK_LOCK", file("wattlark.lock")),
        ]
    }

    /// The program on this computer's data, serving nobody.
    pub fn app(&self) -> Application {
        app::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs(self.envs())
            .create()
    }

    /// Starts the program for tablets at `port`; 0 takes a free one. It listens on this machine
    /// only, so that the firewall has nothing to ask.
    pub async fn start(&self, port: u16) -> Running {
        self.migrate();
        let app = self.app();
        app.scope(ready_to_serve).await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream = listener.local_addr().unwrap();
        let router = app.clone().into_router();
        let serving = tokio::spawn(async move {
            let service = router.into_make_service_with_connect_info::<SocketAddr>();
            let _ = laravel::axum::serve(listener, service).await;
        });
        let front = TlsFront::default();
        let bind = SocketAddr::from(([127, 0, 0, 1], port));
        front
            .start(&self.data().join("tls"), bind, upstream)
            .await
            .unwrap();
        Running {
            app,
            address: front.addr().unwrap(),
            fingerprint: front.fingerprint().unwrap(),
            front,
            serving,
        }
    }
}

/// What `serve` does before it takes a request.
async fn ready_to_serve() {
    laravel::resolve::<SecretBox>().await.unwrap();
    let gate = laravel::resolve::<AuditGate>().await.unwrap();
    let history = gate.verify().await.unwrap();
    assert!(matches!(history, ChainStatus::Intact { .. }), "{history:?}");
    ApplianceProfile::sync_shipped().await.unwrap();
    server_runs::start(now_ms()).await.unwrap();
}

impl Running {
    pub async fn stop(self) {
        self.front.stop().await;
        self.serving.abort();
    }
}
