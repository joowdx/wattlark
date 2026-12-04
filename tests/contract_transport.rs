//! T010: one suite every `Transport` must pass, driven by tests/Fixtures/{klap,tpap}_vectors.json
//! against fake plugs on loopback (constitution VII: O). Test credentials only.

mod tplink_plug;
#[path = "contract_transport/vectors.rs"]
mod vectors;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use app::services::transport::Handshake;
use app::services::{
    Credentials, DriverError, PlugAddress, PlugConnection, PlugDriver, Secret, Transport,
};
use app::support::tplink::klap::Klap;
use app::support::tplink::tpap::Tpap;
use app::support::tplink::{NewTransport, Random, TplinkDriver};
use serde_json::Value;
use tplink_plug::{FakePlug, Kind, LOGIN, hex, klap_vectors, tpap_vectors};

const T: Duration = Duration::from_secs(5);

fn password() -> &'static str {
    klap_vectors()["credentials"]["password"].as_str().unwrap()
}

fn creds(password: &str) -> Credentials {
    Credentials {
        login: LOGIN.into(),
        password: Secret::new(password.into()),
    }
}

/// Hands out `bytes` in order, so the transport's seeds and scalars are the vectors'.
fn replay(bytes: Vec<u8>) -> Random {
    let queue = Arc::new(Mutex::new(VecDeque::from(bytes)));
    Box::new(move |out: &mut [u8]| {
        let mut queue = queue.lock().unwrap();
        out.iter_mut()
            .for_each(|b| *b = queue.pop_front().expect("vector bytes"));
    })
}

struct Bench {
    kind: Kind,
    name: &'static str,
    vectors: &'static Value,
}

impl Bench {
    fn transport(&self) -> Box<dyn Transport> {
        match self.kind {
            Kind::Klap => Box::new(Klap::with_random(replay(hex(
                &self.vectors["klap"]["local_seed"],
            )))),
            Kind::Tpap => {
                let h = &self.vectors["handshake"];
                let x = [vec![0; 16], hex(&h["x"])].concat();
                Box::new(Tpap::with_random(replay(
                    [hex(&h["user_random"]), x].concat(),
                )))
            }
        }
    }

    fn exchanges(&self) -> &'static Value {
        match self.kind {
            Kind::Klap => &self.vectors["klap"]["exchanges"],
            Kind::Tpap => &self.vectors["handshake"]["exchanges"],
        }
    }
}

fn benches() -> Vec<Bench> {
    vec![
        Bench {
            kind: Kind::Klap,
            name: "klap",
            vectors: klap_vectors(),
        },
        Bench {
            kind: Kind::Tpap,
            name: "tpap",
            vectors: tpap_vectors(),
        },
    ]
}

#[tokio::test]
async fn contract_a_handshake_and_requests_replay_the_vectors_byte_for_byte() {
    for bench in benches() {
        let plug = FakePlug::start(bench.kind, "ok", password());
        let mut transport = bench.transport();
        assert_eq!(transport.name(), bench.name);
        let shook = transport
            .handshake(&plug.address(), &creds(password()))
            .await;
        assert_eq!(shook, Ok(Handshake::Established), "{}", bench.name);
        for exchange in bench.exchanges().as_array().unwrap() {
            let plain = exchange["request_plain"].as_str().unwrap();
            let answer = transport.request(plain.as_bytes()).await.unwrap();
            assert_eq!(
                String::from_utf8(answer).unwrap(),
                exchange["response_plain"].as_str().unwrap()
            );
        }
        let sent: Vec<_> = bench
            .exchanges()
            .as_array()
            .unwrap()
            .iter()
            .map(|e| hex(&e["request_body"]))
            .collect();
        assert_eq!(plug.log().request_bodies, sent, "{}", bench.name);
    }
}

#[tokio::test]
async fn contract_a_wrong_password_is_an_auth_error() {
    for bench in benches() {
        let plug = FakePlug::start(bench.kind, "ok", "another-test-password");
        let err = bench
            .transport()
            .handshake(&plug.address(), &creds(password()))
            .await;
        assert_eq!(err, Err(DriverError::Auth), "{}", bench.name);
    }
}

#[tokio::test]
async fn contract_a_closed_port_is_unreachable() {
    for bench in benches() {
        let err = bench
            .transport()
            .handshake("127.0.0.1:9", &creds(password()))
            .await;
        assert!(
            matches!(err, Err(DriverError::Unreachable(_))),
            "{}: {err:?}",
            bench.name
        );
    }
}

#[tokio::test]
async fn contract_a_request_before_the_handshake_is_a_protocol_error() {
    for bench in benches() {
        let err = bench.transport().request(b"{}").await;
        assert!(
            matches!(err, Err(DriverError::Protocol(_))),
            "{}: {err:?}",
            bench.name
        );
    }
}

#[tokio::test]
async fn tpap_is_not_offered_by_a_klap_plug() {
    let plug = FakePlug::start(Kind::Klap, "ok", password());
    let shook = Tpap::new()
        .handshake(&plug.address(), &creds(password()))
        .await;
    assert_eq!(shook, Ok(Handshake::NotOffered));
}

fn driver() -> TplinkDriver {
    let order: Vec<NewTransport> = vec![|| Box::new(Tpap::new()), || Box::new(Klap::new())];
    TplinkDriver::new(order)
}

fn connect(address: &str, password: &str, timeout: Duration) -> Box<dyn PlugConnection> {
    driver().connect(PlugAddress {
        ip: address.into(),
        credentials: creds(password),
        timeout,
    })
}

#[tokio::test]
async fn the_driver_reports_every_vector_error() {
    for kind in [Kind::Klap, Kind::Tpap] {
        let vectors = if kind == Kind::Klap {
            klap_vectors()
        } else {
            tpap_vectors()
        };
        for case in vectors["errors"].as_array().unwrap() {
            let scenario = case["scenario"].as_str().unwrap();
            let matches = case["driver_password_matches"].as_bool().unwrap_or(true);
            let plug =
                FakePlug::start(kind, scenario, if matches { password() } else { "another" });
            let address = case["address"]
                .as_str()
                .map_or_else(|| plug.address(), String::from);
            let timeout = if scenario == "silent" {
                Duration::from_millis(300)
            } else {
                T
            };
            let mut connection = connect(&address, password(), timeout);
            let err = match case["call"].as_str().unwrap() {
                "info" => connection.info().await.map(|_| ()),
                _ => connection.read().await.map(|_| ()),
            }
            .unwrap_err();
            let detail = case["error"]["detail"]
                .as_str()
                .unwrap_or_default()
                .replace("{address}", &address);
            let expected = match case["error"]["kind"].as_str().unwrap() {
                "auth" => DriverError::Auth,
                "timeout" => DriverError::Timeout,
                "unreachable" => DriverError::Unreachable(detail),
                _ => DriverError::Protocol(detail),
            };
            assert_eq!(err, expected, "{kind:?} {scenario}");
            if let Some(message) = case["error"]["message"].as_str() {
                assert_eq!(
                    err.to_string(),
                    message.replace("{address}", &address),
                    "{kind:?} {scenario}"
                );
            }
            let log = plug.log();
            if let Some(paths) = case.get("paths") {
                assert_eq!(
                    serde_json::to_value(&log.paths).unwrap(),
                    *paths,
                    "{kind:?} {scenario}"
                );
            }
            if let Some(subs) = case.get("sub_methods") {
                assert_eq!(
                    serde_json::to_value(&log.sub_methods).unwrap(),
                    *subs,
                    "{kind:?} {scenario}"
                );
            }
        }
    }
}

async fn check_crate(kind: Kind, case: &Value) {
    let scenario = case["scenario"].as_str().unwrap_or("ok");
    let plug = FakePlug::start(kind, scenario, password());
    let mut connection = connect(&plug.address(), password(), T);
    let info = connection.info().await.unwrap();
    let reading = connection.read().await.unwrap();
    let got = serde_json::json!({
        "mac": info.mac.to_string(), "model": info.model,
        "on_time_s": info.on_time_s, "relay_on": info.relay_on,
    });
    assert_eq!(got, case["info"], "{scenario}");
    assert_eq!(
        reading.power_w,
        case["reading"]["power_w"].as_f64().unwrap()
    );
    assert_eq!(reading.voltage_v, case["reading"]["voltage_v"].as_f64());
    assert_eq!(reading.current_a, case["reading"]["current_a"].as_f64());
    let log = serde_json::to_value(plug.log()).unwrap();
    for key in [
        "paths",
        "content_types",
        "sub_methods",
        "login_bodies",
        "request_plains",
        "request_seqs",
        "handshake2_cookie",
    ] {
        if let Some(want) = case.get(key) {
            assert_eq!(log[key], *want, "{scenario} {key}");
        }
    }
}

#[tokio::test]
async fn the_driver_reads_a_plug_as_the_crate_did() {
    check_crate(Kind::Klap, &klap_vectors()["crate_check"]).await;
    for case in tpap_vectors()["crate_check"].as_array().unwrap() {
        check_crate(Kind::Tpap, case).await;
    }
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
