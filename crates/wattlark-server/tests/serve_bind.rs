//! `serve` keeps running after setup when `WATTLARK_BIND` is the loopback address itself.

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

#[tokio::test]
async fn loopback_bind_keeps_serving_after_setup() {
    let dir = tempfile::tempdir().unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut config = config_for(dir.path());
    config.bind = format!("127.0.0.1:{port}").parse().unwrap();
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
    let app = Arc::new(app);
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
    // Wait for the loopback listener.
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let body = format!(r#"{{"login":"{OWNER_LOGIN}","password":"{OWNER_PASSWORD}"}}"#);
    let r = http(port, "POST", "/api/setup", &body).await;
    assert!(r.starts_with("HTTP/1.1 201"), "{r}");

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!server.is_finished(), "serve exited after setup");
    let r = http(port, "GET", "/login", "").await;
    assert!(r.starts_with("HTTP/1.1 200"), "{r}");

    let _ = stop_tx.send(());
    server.await.unwrap().unwrap();
}
