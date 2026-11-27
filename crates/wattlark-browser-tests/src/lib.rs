//! Headless-Chrome checks of the owner screens (005 research R12). Not a default workspace
//! member: run with `cargo test -p wattlark-browser-tests`. When no Chrome is found every test
//! prints a skip notice and passes.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chromiumoxide::Page;
use chromiumoxide::browser::{Browser, BrowserConfig};
use futures::StreamExt;
use tempfile::TempDir;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::task::{JoinHandle, JoinSet};
use wattlark_drivers::fake::{FAKE_DRIVER, FakeLan, PlugState};
use wattlark_server::config::Config;
use wattlark_server::netdiag::{Diagnosis, NetDiag};
use wattlark_server::retention::DiskFreeSpace;
use wattlark_server::time::SystemClock;
use wattlark_server::{App, BuildOptions};

/// Every network check finds the server and router fine and the plug silent, at once: the fake
/// plugs' addresses do not exist, and pinging them would only slow the tests.
struct PlugDown;

#[async_trait::async_trait]
impl NetDiag for PlugDown {
    async fn diagnose(&self, _plug_ip: Option<&str>) -> Diagnosis {
        Diagnosis::PlugUnreachable("fake plug silent".into())
    }
}

/// A wattlark server on a real loopback port, with fake plugs. The browser reaches it through a
/// small TCP relay, so a test can cut the network (`cut`) and bring it back (`resume`).
pub struct Server {
    pub url: String,
    pub lan: FakeLan,
    relay_addr: SocketAddr,
    upstream: SocketAddr,
    relay: Option<JoinHandle<()>>,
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
            netdiag: Arc::new(PlugDown),
            writer_window: Duration::ZERO,
        })
        .await
        .expect("app builds");
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listen");
        let upstream = listener.local_addr().expect("addr");
        let front = TcpListener::bind("127.0.0.1:0").await.expect("relay");
        let relay_addr = front.local_addr().expect("relay addr");
        let url = format!("http://{relay_addr}");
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
            relay_addr,
            upstream,
            relay: Some(relay(front, upstream)),
            stop: Some(tx),
            serving: Some(serving),
            app: Some(app),
            _dir: dir,
        }
    }

    pub fn at(&self, path: &str) -> String {
        format!("{}{path}", self.url)
    }

    /// Drops every open connection and refuses new ones, as if the shop's network went away.
    pub async fn cut(&mut self) {
        if let Some(h) = self.relay.take() {
            h.abort();
            let _ = h.await;
        }
    }

    /// Accepts connections again after `cut`.
    pub async fn resume(&mut self) {
        let mut tries = 0;
        let front = loop {
            match TcpListener::bind(self.relay_addr).await {
                Ok(l) => break l,
                Err(e) if tries < 50 => {
                    tries += 1;
                    let _ = e;
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(e) => panic!("relay port {} not free again: {e}", self.relay_addr),
            }
        };
        self.relay = Some(relay(front, self.upstream));
    }

    pub async fn stop(mut self) {
        self.cut().await;
        if let Some(tx) = self.stop.take() {
            let _ = tx.send(());
        }
        if let Some(h) = self.serving.take() {
            // An event stream still open keeps a graceful shutdown waiting; do not wait for it.
            if tokio::time::timeout(Duration::from_secs(3), h)
                .await
                .is_err()
            {
                eprintln!("server did not stop within 3 s; leaving it");
            }
        }
        if let Some(app) = self.app.take() {
            app.shutdown().await;
        }
    }
}

/// Forwards each connection to `upstream`. Aborting the returned task drops them all.
fn relay(front: TcpListener, upstream: SocketAddr) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut conns = JoinSet::new();
        while let Ok((mut down, _)) = front.accept().await {
            conns.spawn(async move {
                if let Ok(mut up) = TcpStream::connect(upstream).await {
                    let _ = tokio::io::copy_bidirectional(&mut down, &mut up).await;
                }
            });
        }
    })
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

/// A headless Chrome with its own profile directory.
pub struct Chrome {
    pub browser: Browser,
    events: JoinHandle<()>,
    _profile: TempDir,
}

impl Chrome {
    pub async fn close(mut self) {
        let _ = self.browser.close().await;
        let _ = self.browser.wait().await;
        self.events.abort();
    }
}

/// A headless browser at a phone-sized window, or `None` (with a skip notice) when Chrome is
/// missing.
pub async fn browser(test: &str) -> Option<Chrome> {
    let Some(chrome) = chrome_path() else {
        eprintln!("SKIPPED {test}: no Chrome found (set CHROME to its path)");
        return None;
    };
    let profile = tempfile::tempdir().expect("profile dir");
    let config = BrowserConfig::builder()
        .chrome_executable(chrome)
        .user_data_dir(profile.path())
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
    Some(Chrome {
        browser,
        events,
        _profile: profile,
    })
}

/// axe-core, vendored at `fixtures/axe.min.js` (MPL-2.0), or `None` when it is not there.
pub fn axe_source() -> Option<String> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/axe.min.js");
    std::fs::read_to_string(p).ok()
}

/// Runs `expr` in the page (promises are awaited) and returns its JSON value.
pub async fn js(page: &Page, expr: &str) -> serde_json::Value {
    page.evaluate(expr)
        .await
        .unwrap_or_else(|e| panic!("evaluate {expr}: {e}"))
        .into_value()
        .unwrap_or(serde_json::Value::Null)
}

/// Polls `cond` (a JS expression giving a boolean) every 100 ms; returns how long it took, or
/// `None` when `within` passed first. A page still navigating counts as not yet.
pub async fn wait_for(page: &Page, cond: &str, within: Duration) -> Option<Duration> {
    let start = std::time::Instant::now();
    loop {
        let v = match page.evaluate(cond).await {
            Ok(r) => r.into_value().unwrap_or(serde_json::Value::Null),
            Err(_) => serde_json::Value::Null,
        };
        if v == serde_json::Value::Bool(true) {
            return Some(start.elapsed());
        }
        if start.elapsed() > within {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

pub const PLUG_IP: &str = "192.168.1.50";
pub const PLUG_MAC: &str = "AA:BB:CC:DD:EE:01";
const TAPO_LOGIN: &str = "owner@example.com";
const TAPO_PASSWORD: &str = "plug-Secret-7f3a9c";

/// What `seed` made.
pub struct Seeded {
    pub shop: i64,
    pub machine: i64,
    pub device: i64,
}

/// Sets up the owner (signed in in this browser), shop "Main" with the given gap threshold, an
/// account, machine "Washer 1" and one fake plug registered to it — all through the API from
/// the page, as the owner's browser would.
pub async fn seed(server: &Server, page: &Page, gap_threshold_s: u32) -> Seeded {
    server
        .lan
        .add(PLUG_IP, PlugState::new(PLUG_MAC, TAPO_LOGIN, TAPO_PASSWORD));
    page.goto(server.at("/login")).await.expect("open /login");
    let script = format!(
        r#"(async () => {{
  const j = async (method, path, body) => {{
    const r = await fetch(path, {{
      method,
      headers: {{ "Content-Type": "application/json" }},
      body: body === undefined ? undefined : JSON.stringify(body),
    }});
    const t = await r.text();
    if (!r.ok) throw new Error(method + " " + path + " " + r.status + " " + t);
    return t ? JSON.parse(t) : null;
  }};
  const owner = {{ login: "owner", password: "browser-owner-password-1" }};
  await j("POST", "/api/setup", owner);
  await j("POST", "/api/login", owner);
  const shop = await j("POST", "/api/shops", {{ name: "Main", time_zone: "Asia/Manila" }});
  await j("PATCH", "/api/shops/" + shop.id, {{ gap_threshold_s: {gap_threshold_s} }});
  const acct = await j("POST", "/api/shops/" + shop.id + "/accounts",
    {{ vendor: "tplink", login: "{TAPO_LOGIN}", password: "{TAPO_PASSWORD}" }});
  const m = await j("POST", "/api/shops/" + shop.id + "/machines", {{ name: "Washer 1", kind: "washer" }});
  await j("POST", "/api/shops/" + shop.id + "/scan", {{ account_id: acct.id }});
  const d = await j("POST", "/api/shops/" + shop.id + "/devices",
    {{ mac: "{PLUG_MAC}", driver: "{FAKE_DRIVER}", account_id: acct.id, machine_id: m.id }});
  return [shop.id, m.id, d.id];
}})()"#
    );
    let ids = js(page, &script).await;
    let id = |i: usize| ids[i].as_i64().unwrap_or_else(|| panic!("seed: {ids}"));
    Seeded {
        shop: id(0),
        machine: id(1),
        device: id(2),
    }
}
