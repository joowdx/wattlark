//! Headless-Chrome checks of the owner screens (005 research R12). Not a default workspace
//! member: run with `cargo test -p wattlark-browser-tests`. When no Chrome is found every test
//! prints a skip notice and passes.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chromiumoxide::browser::{Browser, BrowserConfig};
use futures::StreamExt;
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use wattlark_drivers::fake::FakeLan;
use wattlark_server::config::Config;
use wattlark_server::netdiag::OsNetDiag;
use wattlark_server::retention::DiskFreeSpace;
use wattlark_server::time::SystemClock;
use wattlark_server::{App, BuildOptions};

/// A wattlark server on a real loopback port, with fake plugs.
pub struct Server {
    pub url: String,
    pub lan: FakeLan,
    stop: Option<oneshot::Sender<()>>,
    serving: Option<JoinHandle<()>>,
    app: Option<App>,
    _dir: TempDir,
}

impl Server {
    pub async fn start() -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
        let lan = FakeLan::new();
        let config = Config {
            db_path: dir.path().join("wattlark.db"),
            bind: "127.0.0.1:0".parse().expect("bind"),
            key_path: dir.path().join("master.key"),
        };
        let app = App::build(BuildOptions {
            free_space: Arc::new(DiskFreeSpace(dir.path().to_path_buf())),
            config,
            clock: Arc::new(SystemClock::new()),
            registry: lan.registry(),
            netdiag: Arc::new(OsNetDiag::system()),
            writer_window: Duration::ZERO,
        })
        .await
        .expect("app builds");
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listen");
        let url = format!("http://{}", listener.local_addr().expect("addr"));
        let router = app.router();
        let (tx, rx) = oneshot::channel::<()>();
        let serving = tokio::spawn(async move {
            let svc = router.into_make_service_with_connect_info::<SocketAddr>();
            let _ = axum::serve(listener, svc)
                .with_graceful_shutdown(async {
                    let _ = rx.await;
                })
                .await;
        });
        Self {
            url,
            lan,
            stop: Some(tx),
            serving: Some(serving),
            app: Some(app),
            _dir: dir,
        }
    }

    pub fn at(&self, path: &str) -> String {
        format!("{}{path}", self.url)
    }

    pub async fn stop(mut self) {
        if let Some(tx) = self.stop.take() {
            let _ = tx.send(());
        }
        if let Some(h) = self.serving.take() {
            let _ = h.await;
        }
        if let Some(app) = self.app.take() {
            app.shutdown().await;
        }
    }
}

/// Chrome or Chromium on this machine: `CHROME` if set, else the usual install places.
pub fn chrome_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CHROME") {
        return Some(PathBuf::from(p));
    }
    let fixed = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
    ];
    fixed.iter().map(PathBuf::from).find(|p| p.exists())
}

/// A headless browser at a phone-sized window, or `None` (with a skip notice) when Chrome is
/// missing.
pub async fn browser(test: &str) -> Option<(Browser, JoinHandle<()>)> {
    let Some(chrome) = chrome_path() else {
        eprintln!("SKIPPED {test}: no Chrome found (set CHROME to its path)");
        return None;
    };
    let config = BrowserConfig::builder()
        .chrome_executable(chrome)
        .window_size(360, 800)
        .arg("--headless=new")
        .build()
        .expect("browser config");
    let (browser, mut handler) = Browser::launch(config).await.expect("launch Chrome");
    let events = tokio::spawn(async move {
        while let Some(ev) = handler.next().await {
            if ev.is_err() {
                break;
            }
        }
    });
    Some((browser, events))
}

/// axe-core, vendored at `fixtures/axe.min.js` (MPL-2.0), or `None` when it is not there.
pub fn axe_source() -> Option<String> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/axe.min.js");
    std::fs::read_to_string(p).ok()
}
