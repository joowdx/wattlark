//! TPAP-only cases: what a KLAP plug says to it, its login bodies, and TPAP over TLS.

use app::services::Transport;
use app::services::transport::Handshake;
use app::support::tplink::tpap::Tpap;

use super::tplink_plug::{FakePlug, Kind, tpap_vectors};
use super::{T, benches, connect, creds, password};

#[tokio::test]
async fn tpap_is_not_offered_by_a_klap_plug() {
    let plug = FakePlug::start(Kind::Klap, "ok", password());
    let shook = Tpap::new()
        .handshake(&plug.address(), &creds(password()))
        .await;
    assert_eq!(shook, Ok(Handshake::NotOffered));
}

#[tokio::test]
async fn the_tpap_login_bodies_are_the_vectors() {
    let h = &tpap_vectors()["handshake"];
    let plug = FakePlug::start(Kind::Tpap, "ok", password());
    let bench = &benches()[1];
    bench
        .transport()
        .handshake(&plug.address(), &creds(password()))
        .await
        .unwrap();
    let raw = plug.log().raw_login_bodies;
    assert_eq!(raw[1], h["register_request"].as_str().unwrap());
    assert_eq!(raw[2], h["share_request"].as_str().unwrap());
}

#[tokio::test]
async fn tpap_over_tls_takes_the_plugs_self_signed_certificate() {
    let plug = FakePlug::start(Kind::Tpap, "ok", password());
    plug.set(|s| s.tls = true);
    connect(&plug.address(), password(), T)
        .read()
        .await
        .unwrap();
    let log = plug.log();
    assert_eq!(log.paths[0], "/");
    assert!(log.tls.len() > 3, "{:?}", log.paths);
    assert!(!log.tls[0], "discover stays plain HTTP");
    assert!(log.tls[1..].iter().all(|&tls| tls), "{:?}", log.tls);
}
