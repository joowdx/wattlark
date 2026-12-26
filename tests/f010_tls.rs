//! 010 research R2: the TLS front's certificate, the client address the app sees through it, and
//! the front staying shut until an owner exists.

#[path = "f010_common/tls.rs"]
mod tls;

use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use app::models::User;
use app::support::tls_front::{Identity, TlsFront};
use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper::body::Bytes;
use laravel::testing::prelude::*;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use serde_json::Value;
use tokio::net::TcpListener;

fn data_dir() -> PathBuf {
    tempfile::tempdir().unwrap().keep()
}

fn create_without_port() -> Application {
    let dir = data_dir();
    app::testing::configure()
        .with_envs([
            ("WATTLARK_DATA", dir.to_str().unwrap()),
            ("WATTLARK_TLS_PORT", "0"),
        ])
        .create()
}

#[test]
fn the_certificate_is_made_once_and_its_pin_is_stable() {
    let dir = data_dir().join("tls");
    let first = Identity::load_or_create(&dir).unwrap();
    let mode = std::fs::metadata(dir.join("key.pem"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    let cert = std::fs::read(dir.join("cert.pem")).unwrap();

    let again = Identity::load_or_create(&dir).unwrap();
    assert_eq!(again.fingerprint(), first.fingerprint());
    assert_eq!(std::fs::read(dir.join("cert.pem")).unwrap(), cert);
    assert_eq!(first.fingerprint().len(), 64);
    assert!(
        first
            .fingerprint()
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );

    let other = Identity::load_or_create(&data_dir().join("tls")).unwrap();
    assert_ne!(other.fingerprint(), first.fingerprint());
}

#[test]
fn a_key_others_can_read_is_refused() {
    let dir = data_dir().join("tls");
    Identity::load_or_create(&dir).unwrap();
    let key = dir.join("key.pem");
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(Identity::load_or_create(&dir).is_err());
}

#[laravel::test]
async fn the_app_sees_the_phone_not_the_front(app: Application) {
    let Some(lan) = lan_ip() else {
        eprintln!("skipped: no non-loopback address on this machine");
        return;
    };
    let upstream = serve(&app).await;
    let front = TlsFront::default();
    let dir = data_dir().join("tls");
    front
        .start(
            &dir,
            SocketAddr::new(IpAddr::from([0, 0, 0, 0]), 0),
            upstream,
        )
        .await
        .unwrap();
    let port = front.addr().unwrap().port();

    // Wrong setup codes are counted by address: the phone's are used up, this machine's are not.
    for _ in 0..5 {
        let (status, body) = setup(SocketAddr::new(lan, port)).await;
        assert_eq!(status, 403, "{body}");
    }
    let (status, body) = setup(SocketAddr::new(lan, port)).await;
    assert_eq!(status, 429, "{body}");
    let (status, body) = setup(SocketAddr::new(IpAddr::from([127, 0, 0, 1]), port)).await;
    assert_eq!(status, 403, "{body}");

    let (connector, seen) = tls::connector();
    let tcp = tokio::net::TcpStream::connect(front.addr().unwrap())
        .await
        .unwrap();
    let name = rustls::pki_types::ServerName::try_from("192.168.1.5").unwrap();
    connector.connect(name, tcp).await.unwrap();
    let shown = seen.lock().unwrap().clone().unwrap();
    let stored = CertificateDer::from_pem_file(dir.join("cert.pem")).unwrap();
    assert_eq!(shown, stored);
    assert_eq!(
        front.fingerprint().as_deref(),
        Some(Identity::load_or_create(&dir).unwrap().fingerprint())
    );
    front.stop().await;
    assert!(!front.is_running());
}

#[laravel::test(app = create_without_port)]
async fn the_front_opens_only_once_an_owner_exists(app: Application) {
    let front = app.resolve::<TlsFront>().await;
    app.tick("tls-front").await.unwrap();
    assert!(!front.is_running(), "listening before setup");

    User::factory().create().await.unwrap();
    app.tick("tls-front").await.unwrap();
    assert!(front.is_running());
    let addr = front.addr().unwrap();
    app.tick("tls-front").await.unwrap();
    assert_eq!(
        front.addr(),
        Some(addr),
        "a second tick started another front"
    );
    front.stop().await;
}

/// The address this machine would use on its LAN; finding it sends nothing.
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip()).filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

async fn serve(app: &Application) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app.clone().into_router();
    tokio::spawn(async move {
        let service = router.into_make_service_with_connect_info::<SocketAddr>();
        let _ = laravel::axum::serve(listener, service).await;
    });
    addr
}

async fn setup(addr: SocketAddr) -> (u16, Value) {
    let request = Request::post("/api/setup")
        .header("host", "localhost")
        .header("content-type", "application/json")
        .header("accept", "application/json")
        .header("x-forwarded-for", "127.0.0.1")
        .body(Full::new(Bytes::from_static(
            br#"{"username":"owner","password":"a-long-enough-pw"}"#,
        )))
        .unwrap();
    let response = tls::send(addr, request).await;
    let status = response.status().as_u16();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}
