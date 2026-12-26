//! Fake TP-Link meters on 127.0.0.1 for the contract suites: the device side of KLAP and TPAP
//! as tests/fixtures/{klap,tpap}_vectors.json describe it, by the scenario names of the
//! vectors' "errors" ("ok" answers everything). Shared by the three contract suites.
#![allow(dead_code)]

mod http;
mod klap;
mod lan;
mod tpap;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use serde_json::{Map, Value};
use tokio::task::JoinHandle;

#[allow(unused_imports)]
pub use lan::FakeTplinkLan;

pub const USERNAME: &str = "owner@example.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Klap,
    Tpap,
}

/// What the meter is and how it answers; `None` fields answer the vectors' exact bytes.
#[derive(Debug, Clone)]
pub struct State {
    pub scenario: String,
    pub password: String,
    pub mac: Option<String>,
    pub relay_on: Option<bool>,
    pub power_w: Option<f64>,
    /// Drops every connection unanswered, as a meter that lost its cable.
    pub cut: bool,
    /// Announces `tls: 1`; TLS connections are served either way.
    pub tls: bool,
}

/// What the meter saw, with `?seq=N` written as `?seq={seq}`.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Log {
    pub paths: Vec<String>,
    pub content_types: Vec<String>,
    pub sub_methods: Vec<String>,
    /// Login bodies with the random values as `{user_random}` and so on, keys sorted.
    pub login_bodies: Vec<String>,
    pub raw_login_bodies: Vec<String>,
    pub request_plains: Vec<String>,
    pub request_seqs: Vec<i32>,
    pub request_bodies: Vec<Vec<u8>>,
    pub handshake2_cookie: Option<String>,
    /// Whether each request in `paths` came over TLS.
    pub tls: Vec<bool>,
}

pub(crate) struct Inner {
    kind: Kind,
    port: u16,
    state: State,
    log: Log,
    klap: klap::Session,
    tpap: tpap::Session,
}

pub struct FakeMeter {
    pub kind: Kind,
    addr: SocketAddr,
    inner: Arc<Mutex<Inner>>,
    server: JoinHandle<()>,
}

impl FakeMeter {
    pub fn start(kind: Kind, scenario: &str, password: &str) -> Self {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let inner = Arc::new(Mutex::new(Inner {
            kind,
            port: addr.port(),
            state: State {
                scenario: scenario.into(),
                password: password.into(),
                mac: None,
                relay_on: None,
                power_w: None,
                cut: false,
                tls: false,
            },
            log: Log::default(),
            klap: klap::Session::default(),
            tpap: tpap::Session::default(),
        }));
        let server = tokio::spawn(http::serve(listener, inner.clone()));
        Self {
            kind,
            addr,
            inner,
            server,
        }
    }

    /// `ip:port`, as a [`app::services::meter_driver::MeterAddress`] takes it.
    pub fn address(&self) -> String {
        self.addr.to_string()
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    pub fn log(&self) -> Log {
        self.lock().log.clone()
    }

    pub fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.lock().state);
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap()
    }
}

impl Drop for FakeMeter {
    fn drop(&mut self) {
        self.server.abort();
    }
}

pub fn klap_vectors() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| fixture("klap_vectors.json"))
}

pub fn tpap_vectors() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| fixture("tpap_vectors.json"))
}

pub fn hex(v: &Value) -> Vec<u8> {
    ::hex::decode(v.as_str().expect("a hex string")).expect("valid hex")
}

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The answer to `method`: the vectors' exact text, or their result with the state applied.
fn answer(kind: Kind, state: &State, method: &str) -> String {
    let exchanges = match kind {
        Kind::Klap => &klap_vectors()["klap"]["exchanges"],
        Kind::Tpap => &tpap_vectors()["handshake"]["exchanges"],
    };
    let index = match method {
        "get_device_info" => 0,
        "get_emeter_data" => 1,
        _ => return r#"{"error_code":-1002}"#.into(),
    };
    let plain = exchanges[index]["response_plain"].as_str().unwrap();
    let overridden = state.mac.is_some() || state.relay_on.is_some() || state.power_w.is_some();
    if !overridden && state.scenario != "bad_mac" {
        return plain.into();
    }
    let mut answer: Value = serde_json::from_str(plain).unwrap();
    let result: &mut Map<String, Value> = answer["result"].as_object_mut().unwrap();
    let on = state.relay_on.unwrap_or(true);
    if index == 0 {
        if let Some(mac) = &state.mac {
            result.insert("mac".into(), mac.replace(':', "-").into());
        }
        if state.scenario == "bad_mac" {
            result.insert("mac".into(), "not-a-mac".into());
        }
        result.insert("device_on".into(), on.into());
    } else if let Some(power_w) = state.power_w {
        let mw = if on { (power_w * 1000.0) as u64 } else { 0 };
        result.insert("power_mw".into(), mw.into());
    }
    answer.to_string()
}

/// A device error the scenario asks for, as `{"error_code":N}`.
fn scenario_code(scenario: &str, prefix: &str) -> Option<String> {
    let code: i64 = scenario.strip_prefix(prefix)?.parse().ok()?;
    Some(format!(r#"{{"error_code":{code}}}"#))
}
