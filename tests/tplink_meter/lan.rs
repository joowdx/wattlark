//! A LAN of fake meters for the scanner suite. Loopback has no broadcast, so a hub socket stands
//! in for the subnet's broadcast address and each meter answers from its own UDP socket.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use app::support::tplink::discovery;
use serde_json::json;
use tokio::net::UdpSocket;
use tokio::task::JoinHandle;

use super::{FakeMeter, Kind};

struct LanMeter {
    meter: FakeMeter,
    socket: Arc<UdpSocket>,
    mac: String,
    task: JoinHandle<()>,
}

#[derive(Default)]
struct Lan {
    meters: BTreeMap<String, LanMeter>,
    unreachable: bool,
}

pub struct FakeTplinkLan {
    password: String,
    hub: SocketAddr,
    lan: Arc<Mutex<Lan>>,
    task: JoinHandle<()>,
}

impl FakeTplinkLan {
    pub async fn new(password: &str) -> Self {
        let hub = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let addr = hub.local_addr().unwrap();
        let lan = Arc::new(Mutex::new(Lan::default()));
        let shared = lan.clone();
        let task = tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            while let Ok((n, from)) = hub.recv_from(&mut buf).await {
                let replies: Vec<_> = {
                    let lan = shared.lock().unwrap();
                    lan.meters
                        .iter()
                        .filter(|_| !lan.unreachable)
                        .map(|(ip, p)| (p.socket.clone(), reply(ip, p, &buf[..n])))
                        .collect()
                };
                for (socket, reply) in replies {
                    let _ = socket.send_to(&reply, from).await;
                }
            }
        });
        Self {
            password: password.into(),
            hub: addr,
            lan,
            task,
        }
    }

    /// A meter that announces `ip` and serves KLAP or TPAP on loopback.
    pub async fn add(&self, ip: &str, mac: &str, kind: Kind) {
        let meter = FakeMeter::start(kind, "ok", &self.password);
        meter.set(|s| s.mac = Some(mac.into()));
        let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
        let (lan, own_ip, own) = (self.lan.clone(), ip.to_string(), socket.clone());
        let task = tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            while let Ok((n, from)) = own.recv_from(&mut buf).await {
                let reply = {
                    let lan = lan.lock().unwrap();
                    let Some(p) = lan.meters.get(&own_ip).filter(|_| !lan.unreachable) else {
                        continue;
                    };
                    reply(&own_ip, p, &buf[..n])
                };
                let _ = own.send_to(&reply, from).await;
            }
        });
        let entry = LanMeter {
            meter,
            socket,
            mac: mac.into(),
            task,
        };
        self.lan.lock().unwrap().meters.insert(ip.into(), entry);
    }

    pub fn with<T>(&self, ip: &str, f: impl FnOnce(&FakeMeter) -> T) -> T {
        f(&self.lan.lock().unwrap().meters[ip].meter)
    }

    pub fn set_reachable(&self, reachable: bool) {
        self.lan.lock().unwrap().unreachable = !reachable;
    }

    /// What a scan of `ip` aims at here: the hub for the broadcast address, else that meter.
    pub fn target(&self, ip: &str) -> String {
        if ip.ends_with(".255") {
            return self.hub.to_string();
        }
        let lan = self.lan.lock().unwrap();
        match lan.meters.get(ip) {
            Some(p) => p.socket.local_addr().unwrap().to_string(),
            None => "127.0.0.1:9".into(),
        }
    }
}

impl Drop for FakeTplinkLan {
    fn drop(&mut self) {
        self.task.abort();
        for p in self.lan.lock().unwrap().meters.values() {
            p.task.abort();
        }
    }
}

/// The meter's answer to a probe, as the vectors' klap_reply/tpap_reply are built.
fn reply(ip: &str, p: &LanMeter, probe: &[u8]) -> Vec<u8> {
    let serial = u32::from_be_bytes(probe[8..12].try_into().unwrap());
    let port = p.meter.port();
    let scheme = match p.meter.kind {
        Kind::Klap => "KLAP",
        Kind::Tpap => "TPAP",
    };
    let mut result = json!({
        "device_id": "0123456789abcdef0123456789abcdef",
        "device_model": "P110M(EU)",
        "device_type": "SMART.TAPOPLUG",
        "ip": ip,
        "mac": p.mac.replace(':', "-"),
        "mgt_encrypt_schm": {
            "encrypt_type": scheme,
            "http_port": port,
            "is_support_https": false,
            "lv": 2,
        },
        "tpap_preferred": p.meter.kind == Kind::Tpap,
    });
    if p.meter.kind == Kind::Tpap {
        result["tpap"] = json!({"dac": 1, "noc": 1, "pake": [2], "port": port, "tls": 0});
    }
    let body = json!({"error_code": 0, "result": result}).to_string();
    discovery::packet(serial, 2, body.as_bytes())
}
