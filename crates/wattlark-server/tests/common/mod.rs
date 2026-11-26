//! Shared test harness (T007): a server on a temp data dir, fake drivers on a fake LAN, a manual
//! clock, and helpers to call the API as the logged-in owner.
#![allow(dead_code)]

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wattlark_drivers::fake::FakeLan;
use wattlark_server::config::Config;
use wattlark_server::store::Store;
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

pub struct TestApp {
    pub dir: TempDir,
    pub app: App,
    pub router: Router,
    pub clock: ManualClock,
    pub lan: FakeLan,
    pub cookie: Option<String>,
}

impl TestApp {
    /// A fresh server with no owner.
    pub async fn new() -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
        Self::start(dir, ManualClock::now(), FakeLan::new()).await
    }

    /// A fresh server with the owner set up and logged in.
    pub async fn with_owner() -> Self {
        let mut t = Self::new().await;
        let r = t.setup(OWNER_LOGIN, OWNER_PASSWORD).await;
        assert_eq!(r.status, StatusCode::CREATED, "setup failed: {}", r.text);
        t.cookie = r.cookie();
        t
    }

    pub async fn start(dir: TempDir, clock: ManualClock, lan: FakeLan) -> Self {
        let app = App::build(BuildOptions {
            config: config_for(dir.path()),
            clock: Arc::new(clock.clone()),
            registry: lan.registry(),
            writer_window: Duration::ZERO,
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
            cookie: None,
        }
    }

    /// Stops the server (flushing writes) and starts a new one on the same data dir.
    pub async fn restart(self) -> Self {
        let Self {
            dir,
            app,
            clock,
            lan,
            cookie,
            ..
        } = self;
        app.shutdown().await;
        let mut t = Self::start(dir, clock, lan).await;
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
