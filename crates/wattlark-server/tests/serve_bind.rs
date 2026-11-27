//! `serve` keeps running after setup, whether `WATTLARK_BIND` is the loopback address itself or a
//! wildcard on the same port, and keeps running when started with an owner already set up.

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::{FakeFree, FakeNetDiag, OWNER_LOGIN, OWNER_PASSWORD, config_for};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use wattlark_drivers::fake::FakeLan;
use wattlark_server::time::ManualClock;
use wattlark_server::{App, BuildOptions};

async fn http(port: u16, method: &str, path: &str, body: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn build(dir: &std::path::Path, bind: &str) -> Arc<App> {
    let mut config = config_for(dir);
    config.bind = bind.parse().unwrap();
    let lan = FakeLan::new();
    let app = App::build(BuildOptions {
        config,
        clock: Arc::new(ManualClock::now()),
        registry: lan.registry(),
        netdiag: Arc::new(FakeNetDiag::default()),
        writer_window: Duration::ZERO,
        free_space: Arc::new(FakeFree::default()),
    })
    .await
    .unwrap();
    Arc::new(app)
}

type Server = tokio::task::JoinHandle<std::io::Result<()>>;

async fn start(app: &Arc<App>, port: u16) -> (Server, tokio::sync::oneshot::Sender<()>) {
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let server = {
        let app = app.clone();
        tokio::spawn(async move {
            wattlark_server::serve(&app, async {
                let _ = stop_rx.await;
            })
            .await
        })
    };
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    (server, stop_tx)
}

async fn setup_owner(port: u16) {
    let body = format!(r#"{{"login":"{OWNER_LOGIN}","password":"{OWNER_PASSWORD}"}}"#);
    let r = http(port, "POST", "/api/setup", &body).await;
    assert!(r.starts_with("HTTP/1.1 201"), "{r}");
}

async fn assert_still_serving(server: &Server, port: u16) {
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!server.is_finished(), "serve exited");
    let r = http(port, "GET", "/login", "").await;
    assert!(r.starts_with("HTTP/1.1 200"), "{r}");
}

async fn stop(server: Server, stop_tx: tokio::sync::oneshot::Sender<()>) {
    let _ = stop_tx.send(());
    server.await.unwrap().unwrap();
}

#[tokio::test]
async fn loopback_bind_keeps_serving_after_setup() {
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    let app = build(dir.path(), &format!("127.0.0.1:{port}")).await;
    let (server, stop_tx) = start(&app, port).await;
    setup_owner(port).await;
    assert_still_serving(&server, port).await;
    stop(server, stop_tx).await;
}

#[tokio::test]
async fn wildcard_bind_keeps_serving_after_setup() {
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    let app = build(dir.path(), &format!("0.0.0.0:{port}")).await;
    let (server, stop_tx) = start(&app, port).await;
    setup_owner(port).await;
    assert_still_serving(&server, port).await;
    stop(server, stop_tx).await;
}

#[tokio::test]
async fn wildcard_bind_keeps_serving_when_owner_exists() {
    let dir = tempfile::tempdir().unwrap();
    let port = free_port();
    {
        let app = build(dir.path(), &format!("127.0.0.1:{port}")).await;
        let (server, stop_tx) = start(&app, port).await;
        setup_owner(port).await;
        stop(server, stop_tx).await;
        let Ok(app) = Arc::try_unwrap(app) else {
            panic!("app still shared after serve stopped");
        };
        app.shutdown().await;
    }
    let app = build(dir.path(), &format!("0.0.0.0:{port}")).await;
    let (server, stop_tx) = start(&app, port).await;
    assert_still_serving(&server, port).await;
    stop(server, stop_tx).await;
}
