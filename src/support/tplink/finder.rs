//! Finds Tapo meters with the discovery question on UDP port 20002. A meter's answer has its
//! model, MAC address and way to sign in, so the finder never signs in.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use async_trait::async_trait;
use nix::net::if_::InterfaceFlags;
use serde_json::Value;
use tokio::net::UdpSocket;
use tokio::time::{Instant, sleep_until};

use super::discovery::{self, AuthProtocol};
use super::driver::{DRIVER, MAKER, MODELS};
use crate::services::meter_driver::SignIn;
use crate::services::meter_finder::{Found, Identified, MeterFinder, What};
use crate::support::Network;

const ASK_AGAIN: Duration = Duration::from_secs(3);

pub struct TplinkFinder {
    network: SocketAddr,
}

impl Default for TplinkFinder {
    fn default() -> Self {
        Self::on(SocketAddr::new(Ipv4Addr::BROADCAST.into(), discovery::PORT))
    }
}

impl TplinkFinder {
    /// A finder whose scans ask at `network` in place of the whole network.
    pub fn on(network: SocketAddr) -> Self {
        Self { network }
    }
}

#[async_trait]
impl MeterFinder for TplinkFinder {
    fn driver(&self) -> &'static str {
        DRIVER
    }

    async fn scan(&self, time: Duration) -> Vec<Found> {
        all_found(ask(&destinations(self.network), time, ASK_AGAIN, None).await)
    }

    /// One socket asks all addresses, and those that did not answer in `time` once more.
    async fn sweep(&self, network: Network, time: Duration) -> Vec<Found> {
        let port = self.network.port();
        let to: Vec<_> = network.addresses().map(|ip| (ip, port).into()).collect();
        all_found(ask(&to, time * 2, time, None).await)
    }

    async fn identify(&self, ip: &str, time: Duration) -> Identified {
        let Some(at) = destination(ip) else {
            return Identified::Nothing;
        };
        let answers = ask(&[at], time, ASK_AGAIN, Some(at.ip()))
            .await
            .unwrap_or_default();
        match answers.first() {
            None => Identified::Nothing,
            Some((from, answer)) => answer
                .as_ref()
                .and_then(|answer| found(*from, answer))
                .map_or(Identified::SomethingElse, Identified::Found),
        }
    }
}

type Answer = (SocketAddr, Option<Value>);

fn all_found(answers: io::Result<Vec<Answer>>) -> Vec<Found> {
    let answers = answers.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "cannot ask the network for Tapo meters");
        Vec::new()
    });
    let found = |(from, answer): &Answer| found(*from, answer.as_ref()?);
    answers.iter().filter_map(found).collect()
}

/// Asks at `to` every `again` until `time` is over and gives one answer from each device; with
/// `only`, the first from that address.
async fn ask(
    to: &[SocketAddr],
    time: Duration,
    again: Duration,
    only: Option<IpAddr>,
) -> io::Result<Vec<Answer>> {
    let ipv4 = to.iter().all(SocketAddr::is_ipv4);
    let any = if ipv4 { "0.0.0.0:0" } else { "[::]:0" };
    let socket = UdpSocket::bind(any).await?;
    socket.set_broadcast(true)?;
    let mut serial = [0u8; 4];
    rand::fill(&mut serial);
    let probe = discovery::probe(u32::from_be_bytes(serial));

    let deadline = Instant::now() + time;
    let mut next = Instant::now();
    let mut seen = HashSet::new();
    let mut answers = Vec::new();
    let mut buf = vec![0u8; 4096];
    loop {
        tokio::select! {
            _ = sleep_until(deadline) => return Ok(answers),
            _ = sleep_until(next) => {
                // A send that fails is no answer; the next one may get through.
                for to in to {
                    let _ = socket.send_to(&probe, to).await;
                }
                next += again;
            }
            received = socket.recv_from(&mut buf) => {
                let Ok((n, from)) = received else { continue };
                if only.is_some_and(|ip| ip != from.ip()) || !seen.insert(from) {
                    continue;
                }
                answers.push((from, discovery::parse_reply(&buf[..n])));
                if only.is_some() {
                    return Ok(answers);
                }
            }
        }
    }
}

/// What a device says it is; none when it does not answer as one of TP-Link's.
fn found(from: SocketAddr, answer: &Value) -> Option<Found> {
    let mac = discovery::mac(answer)?;
    let ip = discovery::ip(answer).map_or_else(|| from.ip().to_string(), String::from);
    let old = matches!(
        discovery::auth_protocol(answer),
        AuthProtocol::Aes | AuthProtocol::AesSsl
    );
    let what = match discovery::model(answer) {
        None => What::Unknown(SignIn::Account),
        Some(code) => match MODELS.iter().find(|m| m.is(code) && !old) {
            Some(model) => What::Supported(model),
            None => What::Unsupported(format!("{MAKER} {code}")),
        },
    };
    Some(Found {
        mac,
        ip,
        name: None,
        asks_password: Some(true),
        what,
    })
}

/// `ip` on the discovery port, or `ip:port`.
pub fn destination(target: &str) -> Option<SocketAddr> {
    let bare = || target.parse::<IpAddr>().ok();
    target
        .parse()
        .ok()
        .or_else(|| bare().map(|ip| SocketAddr::new(ip, discovery::PORT)))
}

/// Where a question for `destination` goes. macOS refuses to send to the limited broadcast
/// 255.255.255.255, so a whole-network scan also goes to each interface's own broadcast address.
pub fn destinations(destination: SocketAddr) -> Vec<SocketAddr> {
    let mut all = vec![destination];
    if destination.ip() != IpAddr::V4(Ipv4Addr::BROADCAST) {
        return all;
    }
    let interfaces = nix::ifaddrs::getifaddrs().into_iter().flatten();
    for i in interfaces.filter(|i| !i.flags.contains(InterfaceFlags::IFF_LOOPBACK)) {
        if let Some(b) = i.broadcast.as_ref().and_then(|b| b.as_sockaddr_in()) {
            let to = SocketAddr::new(IpAddr::V4(b.ip()), destination.port());
            if !all.contains(&to) {
                all.push(to);
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn what(model: &str, scheme: &str) -> Option<What> {
        let answer = json!({"result": {
            "device_model": model,
            "mac": "AA-BB-CC-00-00-01",
            "mgt_encrypt_schm": {"encrypt_type": scheme},
        }});
        found("10.0.0.5:20002".parse().unwrap(), &answer).map(|f| f.what)
    }

    #[test]
    fn a_model_is_known_without_its_region_and_an_old_sign_in_is_not_supported() {
        let Some(What::Supported(model)) = what("P110M(EU)", "KLAP") else {
            panic!("not supported");
        };
        assert!(model.is("P110M"));
        let bulb = What::Unsupported("Tapo L530".into());
        assert_eq!(what("L530(EU)", "KLAP"), Some(bulb));
        let old = What::Unsupported("Tapo P110".into());
        assert_eq!(what("P110(US)", "AES"), Some(old));
        assert_eq!(what("", "KLAP"), Some(What::Unknown(SignIn::Account)));
    }

    #[test]
    fn an_answer_without_a_mac_address_is_no_meter() {
        let from = "10.0.0.5:20002".parse().unwrap();
        assert_eq!(found(from, &json!({"hello": "world"})), None);
    }
}
