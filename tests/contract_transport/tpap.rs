//! TPAP-only cases: what a KLAP meter says to it, its login bodies, and TPAP over TLS.

use app::services::Transport;
use app::services::transport::Handshake;
use app::support::tplink::tpap::Tpap;

use super::tplink_meter::{FakeMeter, Kind, tpap_vectors};
use super::{T, benches, connect, creds, password};

#[tokio::test]
async fn tpap_is_not_offered_by_a_klap_meter() {
    let meter = FakeMeter::start(Kind::Klap, "ok", password());
    let shook = Tpap::new()
        .handshake(&meter.address(), &creds(password()))
        .await;
    assert_eq!(shook, Ok(Handshake::NotOffered));
}

#[tokio::test]
async fn the_tpap_login_bodies_are_the_vectors() {
    let h = &tpap_vectors()["handshake"];
    let meter = FakeMeter::start(Kind::Tpap, "ok", password());
    let bench = &benches()[1];
    bench
        .transport()
        .handshake(&meter.address(), &creds(password()))
        .await
        .unwrap();
    let raw = meter.log().raw_login_bodies;
    assert_eq!(raw[1], h["register_request"].as_str().unwrap());
    assert_eq!(raw[2], h["share_request"].as_str().unwrap());
}

#[tokio::test]
async fn tpap_over_tls_takes_the_meters_self_signed_certificate() {
    let meter = FakeMeter::start(Kind::Tpap, "ok", password());
    meter.set(|s| s.tls = true);
    connect(&meter.address(), password(), T)
        .read()
        .await
        .unwrap();
    let log = meter.log();
    assert_eq!(log.paths[0], "/");
    assert!(log.tls.len() > 3, "{:?}", log.paths);
    assert!(!log.tls[0], "discover stays plain HTTP");
    assert!(log.tls[1..].iter().all(|&tls| tls), "{:?}", log.tls);
}
