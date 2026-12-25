//! A simulated Shelly on 127.0.0.1: its web server with the digest sign-in, and a socket that
//! stands in for the network where it answers mDNS questions. It answers with the files of
//! tests/fixtures/shelly.
#![allow(dead_code)]

mod digest;
mod http;

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{Value, json};
use tokio::net::UdpSocket;
use tokio::task::JoinHandle;

/// Wrong passwords it takes before it locks.
const TRIES: u32 = 10;

const POWERS: [&str; 5] = [
    "apower",
    "act_power",
    "a_act_power",
    "b_act_power",
    "c_act_power",
];

/// How its web server behaves, whatever it is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Good,
    /// Drops every connection unanswered, and no question gets to it.
    Gone,
    /// Takes the request and never answers.
    Hangs,
    /// Ends in the middle of the answer.
    CutsOff,
}

#[derive(Debug, Clone)]
pub struct State {
    /// The answer of `GET /shelly`.
    pub about: Value,
    /// The answer of `Shelly.GetStatus`.
    pub status: Value,
    pub password: Option<String>,
    pub line: Line,
    /// How many requests one number of its sign-in is good for.
    pub nonce_for: u32,
    /// What it answers to an mDNS question.
    pub announces: String,
}

/// What it was asked.
#[derive(Debug, Clone, Default)]
pub struct Log {
    pub about: u64,
    pub status: u64,
    /// Requests other than the two that are allowed.
    pub unlisted: u64,
    /// Requests that had a sign-in with them, by path.
    pub signed: BTreeMap<String, u64>,
    pub refused: u64,
    pub questions: Vec<Vec<u8>>,
}

pub(crate) struct Inner {
    state: State,
    log: Log,
    sign_in: digest::Session,
}

pub struct FakeShelly {
    addr: SocketAddr,
    network: SocketAddr,
    inner: Arc<Mutex<Inner>>,
    tasks: [JoinHandle<()>; 2],
}

impl FakeShelly {
    /// The meter of a file of tests/fixtures/shelly, with the password `password` if any.
    pub async fn start(file: &str, password: Option<&str>) -> Self {
        let answers = fixture(file);
        // The first generation has its id only in the name that it announces.
        let id = answers["shelly"]["id"].as_str().unwrap_or("shelly1pm-01");
        let state = State {
            announces: format!("{id}._http._tcp.local"),
            about: answers["shelly"].clone(),
            status: answers["status"].clone(),
            password: None,
            line: Line::Good,
            nonce_for: 1000,
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let network = socket.local_addr().unwrap();
        let inner = Arc::new(Mutex::new(Inner {
            state,
            log: Log::default(),
            sign_in: digest::Session::default(),
        }));
        let tasks = [
            tokio::spawn(http::serve(listener, inner.clone())),
            tokio::spawn(answer_questions(socket, inner.clone())),
        ];
        let meter = Self {
            addr,
            network,
            inner,
            tasks,
        };
        meter.set_password(password);
        meter
    }

    /// `ip:port`, as a driver takes it.
    pub fn address(&self) -> String {
        self.addr.to_string()
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// Where a scan asks in place of the whole network.
    pub fn network(&self) -> SocketAddr {
        self.network
    }

    pub fn log(&self) -> Log {
        self.lock().log.clone()
    }

    pub fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.lock().state);
    }

    pub fn set_password(&self, password: Option<&str>) {
        self.set(|s| {
            s.password = password.map(str::to_owned);
            let asks = if s.about["gen"].is_null() {
                "auth"
            } else {
                "auth_en"
            };
            s.about[asks] = password.is_some().into();
        });
    }

    pub fn set_mac(&self, mac: &str) {
        let told: Value = mac.replace(':', "").into();
        self.set(|s| {
            s.about["mac"] = told.clone();
            if !s.status.is_null() {
                s.status["sys"]["mac"] = told;
            }
        });
    }

    /// Gives every power of the meter as `value`.
    pub fn set_powers(&self, value: &Value) {
        self.each_part(|_, part| {
            for name in POWERS {
                if let Some(power) = part.get_mut(name) {
                    *power = value.clone();
                }
            }
        });
    }

    /// Takes the power away from one channel.
    pub fn silence(&self, number: usize) {
        let id = format!(":{}", number - 1);
        let wire = ["a", "b", "c"].get(number - 1).copied().unwrap_or_default();
        self.each_part(|name, part| {
            let fields: &[&str] = match name {
                "em:0" => &[&format!("{wire}_act_power")],
                _ if name.ends_with(&id) => &["apower", "act_power"],
                _ => return,
            };
            for field in fields {
                if let Some(power) = part.get_mut(*field) {
                    *power = Value::Null;
                }
            }
        });
    }

    pub fn switch(&self, on: bool) {
        self.each_part(|name, part| {
            if name.starts_with("switch:") {
                part["output"] = on.into();
            }
        });
    }

    fn each_part(&self, change: impl Fn(&str, &mut Value)) {
        self.set(|s| {
            for (name, part) in s.status.as_object_mut().unwrap() {
                if part.is_object() {
                    change(name, part);
                }
            }
        });
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap()
    }
}

impl Drop for FakeShelly {
    fn drop(&mut self) {
        self.tasks.iter().for_each(JoinHandle::abort);
    }
}

fn fixture(file: &str) -> Value {
    let path = format!(
        "{}/tests/fixtures/shelly/{file}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

async fn answer_questions(socket: UdpSocket, inner: Arc<Mutex<Inner>>) {
    let mut buf = [0u8; 2048];
    while let Ok((n, from)) = socket.recv_from(&mut buf).await {
        let answer = {
            let mut inner = inner.lock().unwrap();
            if inner.state.line == Line::Gone {
                continue;
            }
            inner.log.questions.push(buf[..n].to_vec());
            inner.state.announces.clone()
        };
        let _ = socket.send_to(answer.as_bytes(), from).await;
    }
}

/// The body of a refusal, as firmware 1 and 2 send it.
fn refusal() -> Value {
    json!({"code": 401, "message": "Unauthorized"})
}
