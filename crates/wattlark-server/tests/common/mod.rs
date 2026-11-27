//! Shared test harness (T007): a server on a temp data dir, fake drivers on a fake LAN, a manual
//! clock, and helpers to call the API as the logged-in owner.
#![allow(dead_code)]

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wattlark_drivers::fake::{FakeLan, FakePlug, PlugState};
use wattlark_server::config::Config;
use wattlark_server::netdiag::{Diagnosis, NetDiag};
use wattlark_server::store::Store;
use wattlark_server::store::events::EventRow;
use wattlark_server::time::{Clock, ManualClock};
use wattlark_server::{App, BuildOptions};

pub const OWNER_LOGIN: &str = "owner";
pub const OWNER_PASSWORD: &str = "test-owner-password-1";

pub fn local() -> SocketAddr {
    "127.0.0.1:50000".parse().unwrap()
}

pub fn remote() -> SocketAddr {
    "192.168.1.20:50000".parse().unwrap()
}

pub fn config_for(dir: &std::path::Path) -> Config {
    Config {
        db_path: dir.join("wattlark.db"),
        bind: "127.0.0.1:0".parse().unwrap(),
        key_path: dir.join("master.key"),
    }
}

pub struct Resp {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
    pub text: String,
}

impl Resp {
    pub fn cookie(&self) -> Option<String> {
        self.headers
            .get(header::SET_COOKIE)?
            .to_str()
            .ok()?
            .split(';')
            .next()
            .map(str::to_string)
    }
}

/// Scripted network diagnosis (T040): answers from a queue, then a default; records each call's
/// plug address.
#[derive(Clone, Default)]
pub struct FakeNetDiag(Arc<Mutex<FakeDiagInner>>);

#[derive(Default)]
struct FakeDiagInner {
    script: VecDeque<Diagnosis>,
    default: Option<Diagnosis>,
    calls: Vec<Option<String>>,
}

impl FakeNetDiag {
    /// The next call answers `d`.
    pub fn push(&self, d: Diagnosis) {
        self.lock().script.push_back(d);
    }

    /// Calls with nothing queued answer `d` (initially: plug unreachable).
    pub fn set_default(&self, d: Diagnosis) {
        self.lock().default = Some(d);
    }

    pub fn calls(&self) -> Vec<Option<String>> {
        self.lock().calls.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeDiagInner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl NetDiag for FakeNetDiag {
    async fn diagnose(&self, plug_ip: Option<&str>) -> Diagnosis {
        let mut s = self.lock();
        s.calls.push(plug_ip.map(str::to_string));
        s.script.pop_front().unwrap_or_else(|| {
            s.default.clone().unwrap_or_else(|| {
                Diagnosis::PlugUnreachable("fake: router answered, plug did not".into())
            })
        })
    }
}

/// Free disk space the server sees; [`FakeFree::UNREADABLE`] makes reading it fail.
#[derive(Clone)]
pub struct FakeFree(Arc<AtomicU64>);

impl FakeFree {
    pub const UNREADABLE: u64 = u64::MAX;

    pub fn set(&self, bytes: u64) {
        self.0.store(bytes, Ordering::SeqCst);
    }
}

impl Default for FakeFree {
    fn default() -> Self {
        Self(Arc::new(AtomicU64::new(1_000_000_000_000)))
    }
}

impl wattlark_server::retention::FreeSpace for FakeFree {
    fn free_bytes(&self) -> std::io::Result<u64> {
        match self.0.load(Ordering::SeqCst) {
            Self::UNREADABLE => Err(std::io::Error::other("fake: unreadable")),
            b => Ok(b),
        }
    }
}

pub struct TestApp {
    pub dir: TempDir,
    pub app: App,
    pub router: Router,
    pub clock: ManualClock,
    pub lan: FakeLan,
    pub diag: FakeNetDiag,
    pub free: FakeFree,
    pub cookie: Option<String>,
}

impl TestApp {
    /// A fresh server with no owner.
    pub async fn new() -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
        Self::start(
            dir,
            ManualClock::now(),
            FakeLan::new(),
            FakeNetDiag::default(),
            FakeFree::default(),
        )
        .await
    }

    /// A fresh server with the owner set up and logged in.
    pub async fn with_owner() -> Self {
        let mut t = Self::new().await;
        let r = t.setup(OWNER_LOGIN, OWNER_PASSWORD).await;
        assert_eq!(r.status, StatusCode::CREATED, "setup failed: {}", r.text);
        t.cookie = r.cookie();
        t
    }

    pub async fn start(
        dir: TempDir,
        clock: ManualClock,
        lan: FakeLan,
        diag: FakeNetDiag,
        free: FakeFree,
    ) -> Self {
        let app = App::build(BuildOptions {
            config: config_for(dir.path()),
            clock: Arc::new(clock.clone()),
            registry: lan.registry(),
            netdiag: Arc::new(diag.clone()),
            writer_window: Duration::ZERO,
            free_space: Arc::new(free.clone()),
        })
        .await
        .expect("app builds");
        let router = app.router();
        Self {
            dir,
            app,
            router,
            clock,
            lan,
            diag,
            free,
            cookie: None,
        }
    }

    /// Stops the server (flushing writes) and starts a new one on the same data dir.
    pub async fn restart(self) -> Self {
        self.restart_with(0, |_| {}).await
    }

    /// Stops the server, lets `ms` pass while it is down, and starts it again.
    pub async fn restart_after(self, ms: i64) -> Self {
        self.restart_with(ms, |_| {}).await
    }

    /// Like [`TestApp::restart_after`], running `while_down` on the data dir before starting.
    pub async fn restart_with(self, ms: i64, while_down: impl FnOnce(&std::path::Path)) -> Self {
        let Self {
            dir,
            app,
            clock,
            lan,
            diag,
            free,
            cookie,
            ..
        } = self;
        app.shutdown().await;
        clock.advance(ms);
        while_down(dir.path());
        let mut t = Self::start(dir, clock, lan, diag, free).await;
        t.cookie = cookie;
        t
    }

    pub fn store(&self) -> &Store {
        &self.app.state.store
    }

    pub fn now(&self) -> i64 {
        self.clock.wall_ms()
    }

    pub async fn setup(&self, login: &str, password: &str) -> Resp {
        self.call_from(
            local(),
            None,
            Method::POST,
            "/api/setup",
            Some(json!({ "login": login, "password": password })),
        )
        .await
    }

    pub async fn login(&self, login: &str, password: &str) -> Resp {
        self.call_from(
            local(),
            None,
            Method::POST,
            "/api/login",
            Some(json!({ "login": login, "password": password })),
        )
        .await
    }

    /// Calls as the logged-in owner from the loopback address.
    pub async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Resp {
        self.call_from(local(), self.cookie.as_deref(), method, path, body)
            .await
    }

    pub async fn get(&self, path: &str) -> Resp {
        self.call(Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Resp {
        self.call(Method::POST, path, Some(body)).await
    }

    pub async fn patch(&self, path: &str, body: Value) -> Resp {
        self.call(Method::PATCH, path, Some(body)).await
    }

    pub async fn put(&self, path: &str, body: Value) -> Resp {
        self.call(Method::PUT, path, Some(body)).await
    }

    pub async fn call_from(
        &self,
        peer: SocketAddr,
        cookie: Option<&str>,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Resp {
        let mut req = Request::builder().method(method).uri(path);
        if let Some(c) = cookie {
            req = req.header(header::COOKIE, c);
        }
        let body = match body {
            Some(v) => {
                req = req.header(header::CONTENT_TYPE, "application/json");
                Body::from(v.to_string())
            }
            None => Body::empty(),
        };
        let mut req = req.body(body).unwrap();
        req.extensions_mut().insert(ConnectInfo(peer));
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes).to_string();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Resp {
            status,
            headers,
            body,
            text,
        }
    }

    /// Waits until every write sent so far is committed.
    pub async fn flush(&self) {
        self.app.state.writer.flush().await.expect("writer running");
    }

    /// Count of rows in `table` (test helper; table names are literals in tests).
    pub async fn count(&self, table: &str) -> i64 {
        sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
            .fetch_one(self.store().reader())
            .await
            .unwrap()
    }
}

/// One server-sent event.
#[derive(Debug, Clone)]
pub struct SseEvent {
    pub event: String,
    pub data: Value,
}

/// An open `text/event-stream` response, read event by event.
pub struct SseStream {
    pub status: StatusCode,
    pub content_type: String,
    body: Body,
    buf: String,
}

impl SseStream {
    /// The next event, or None if none arrives within `ms` of real time.
    pub async fn next_within(&mut self, ms: u64) -> Option<SseEvent> {
        let deadline = tokio::time::Instant::now() + Duration::from_millis(ms);
        loop {
            if let Some(end) = self.buf.find("\n\n") {
                let raw: String = self.buf.drain(..end + 2).collect();
                let mut event = String::from("message");
                let mut data = String::new();
                for line in raw.lines() {
                    if let Some(v) = line.strip_prefix("event:") {
                        event = v.trim().to_string();
                    } else if let Some(v) = line.strip_prefix("data:") {
                        data.push_str(v.trim_start());
                    }
                }
                if data.is_empty() {
                    continue; // keep-alive comment
                }
                let data = serde_json::from_str(&data).expect("event data is JSON");
                return Some(SseEvent { event, data });
            }
            let frame = tokio::time::timeout_at(deadline, self.body.frame())
                .await
                .ok()??;
            if let Ok(bytes) = frame.expect("body frame").into_data() {
                self.buf.push_str(&String::from_utf8_lossy(&bytes));
            }
        }
    }

    /// The next event that is not a keep-alive, panicking after 2 s.
    pub async fn next(&mut self) -> SseEvent {
        self.next_within(2000).await.expect("an event within 2 s")
    }
}

impl TestApp {
    /// Opens an event stream as the logged-in owner.
    pub async fn stream(&self, path: &str) -> SseStream {
        let mut req = Request::builder().method(Method::GET).uri(path);
        if let Some(c) = &self.cookie {
            req = req.header(header::COOKIE, c);
        }
        let mut req = req.body(Body::empty()).unwrap();
        req.extensions_mut().insert(ConnectInfo(local()));
        let res = self.router.clone().oneshot(req).await.unwrap();
        SseStream {
            status: res.status(),
            content_type: res
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_string(),
            body: res.into_body(),
            buf: String::new(),
        }
    }

    /// The owner's user id.
    pub async fn owner_id(&self) -> i64 {
        self.scalar("SELECT min(id) FROM users").await
    }
}

pub const PLUG_MAC: &str = "AA:BB:CC:DD:EE:01";
pub const PLUG_IP: &str = "192.168.1.50";
pub const TAPO_LOGIN: &str = "owner@example.com";
/// A distinctive password so leak tests can search for it.
pub const TAPO_PASSWORD: &str = "plug-Secret-7f3a9c";

/// Ids from [`TestApp::register_plug`].
pub struct Fixture {
    pub shop: i64,
    pub account: i64,
    pub machine: i64,
    pub device: i64,
    pub plug: FakePlug,
}

impl TestApp {
    /// Waits (real time, 5 s cap) until every running poller has finished its tick for the
    /// current monotonic time and the clock watch has run every check due by then, then flushes
    /// the writer.
    pub async fn settle(&self) {
        let sup = &self.app.state.supervisor;
        let beat = &self.app.state.beat;
        let target = self.clock.mono_ms();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            let done = beat.next_due_mono() > target
                && sup
                    .running()
                    .into_iter()
                    .all(|id| sup.live().get(id).is_some_and(|l| l.tick_mono >= target));
            if done {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "pollers did not settle at mono {target}: heartbeat due {}, ticks {:?}",
                beat.next_due_mono(),
                sup.running()
                    .into_iter()
                    .map(|id| (id, sup.live().get(id).map(|l| l.tick_mono)))
                    .collect::<Vec<_>>()
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        self.flush().await;
    }

    /// One poll period: advance 1 s and let every poller tick.
    pub async fn step(&self) {
        self.clock.advance(1000);
        self.settle().await;
    }

    pub async fn run_secs(&self, secs: u32) {
        for _ in 0..secs {
            self.step().await;
        }
    }

    pub async fn create_shop(&self, name: &str) -> i64 {
        let r = self
            .post(
                "/api/shops",
                json!({ "name": name, "time_zone": "Asia/Manila" }),
            )
            .await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
        r.body["id"].as_i64().unwrap()
    }

    pub async fn create_account(&self, shop: i64, login: &str, password: &str) -> i64 {
        let r = self
            .post(
                &format!("/api/shops/{shop}/accounts"),
                json!({ "vendor": "tplink", "login": login, "password": password }),
            )
            .await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
        r.body["id"].as_i64().unwrap()
    }

    pub async fn create_machine(&self, shop: i64, name: &str) -> i64 {
        let r = self
            .post(
                &format!("/api/shops/{shop}/machines"),
                json!({ "name": name, "kind": "washer" }),
            )
            .await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
        r.body["id"].as_i64().unwrap()
    }

    /// Puts a fake plug on the LAN and returns it.
    pub fn add_plug(&self, ip: &str, mac: &str) -> FakePlug {
        self.lan
            .add(ip, PlugState::new(mac, TAPO_LOGIN, TAPO_PASSWORD))
    }

    /// Registers a device after a scan, optionally on a machine. Returns the response.
    pub async fn register(&self, shop: i64, account: i64, mac: &str, machine: Option<i64>) -> Resp {
        self.post(
            &format!("/api/shops/{shop}/devices"),
            json!({
                "mac": mac,
                "driver": wattlark_drivers::fake::FAKE_DRIVER,
                "account_id": account,
                "machine_id": machine,
            }),
        )
        .await
    }

    pub async fn scan(&self, shop: i64, account: i64) -> Resp {
        self.post(
            &format!("/api/shops/{shop}/scan"),
            json!({ "account_id": account }),
        )
        .await
    }

    /// Shop "Main", account, machine "Washer 1", one plug found by a scan and registered to it.
    pub async fn register_plug(&self) -> Fixture {
        let shop = self.create_shop("Main").await;
        let account = self.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
        let machine = self.create_machine(shop, "Washer 1").await;
        let plug = self.add_plug(PLUG_IP, PLUG_MAC);
        let r = self.scan(shop, account).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.text);
        let r = self.register(shop, account, PLUG_MAC, Some(machine)).await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
        let device = r.body["id"].as_i64().unwrap();
        Fixture {
            shop,
            account,
            machine,
            device,
            plug,
        }
    }

    /// Every event of a device, oldest first.
    pub async fn events_for(&self, device: i64) -> Vec<EventRow> {
        sqlx::query_as("SELECT * FROM events WHERE device_id = ? ORDER BY id")
            .bind(device)
            .fetch_all(self.store().reader())
            .await
            .unwrap()
    }

    /// Events of one kind for a shop, oldest first.
    pub async fn shop_events(&self, shop: i64, kind: &str) -> Vec<EventRow> {
        sqlx::query_as("SELECT * FROM events WHERE shop_id = ? AND kind = ? ORDER BY id")
            .bind(shop)
            .bind(kind)
            .fetch_all(self.store().reader())
            .await
            .unwrap()
    }

    /// Newest reading timestamp of a device.
    pub async fn last_reading_ms(&self, device: i64) -> i64 {
        self.scalar(&format!(
            "SELECT max(ts_ms) FROM readings WHERE device_id = {device}"
        ))
        .await
    }

    pub async fn scalar(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sql)
            .fetch_one(self.store().reader())
            .await
            .unwrap()
    }
}
