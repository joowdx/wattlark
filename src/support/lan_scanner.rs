//! Finds Tapo meters with the discovery broadcast on UDP 20002, then logs in to each device that
//! answers to learn whether these credentials open it.

use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use nix::net::if_::InterfaceFlags;
use serde_json::Value;
use tokio::net::UdpSocket;
use tokio::time::{Instant, sleep_until};

use crate::services::{Credentials, DriverError, Found, NetworkScanner, PlugAddress, PlugDriver};
use crate::support::tplink::discovery::{self, AuthProtocol};

const PROBE_INTERVAL: Duration = Duration::from_secs(3);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5);

pub struct LanScanner {
    driver: Arc<dyn PlugDriver>,
}

impl LanScanner {
    /// Scans for the devices `driver` handles, logging in through it.
    pub fn new(driver: Arc<dyn PlugDriver>) -> Self {
        Self { driver }
    }

    async fn examine(
        &self,
        from: SocketAddr,
        message: Option<Value>,
        credentials: &Credentials,
    ) -> Outcome {
        let message = message.unwrap_or_default();
        if matches!(
            discovery::auth_protocol(&message),
            AuthProtocol::Aes | AuthProtocol::AesSsl
        ) {
            return Outcome::Skipped;
        }
        let host = match from.ip() {
            IpAddr::V4(ip) => ip.to_string(),
            IpAddr::V6(ip) => format!("[{ip}]"),
        };
        let ip = match discovery::http_port(&message) {
            Some(port) if port != 80 => format!("{host}:{port}"),
            _ => host,
        };
        let address = PlugAddress {
            ip,
            credentials: credentials.clone(),
            timeout: LOGIN_TIMEOUT,
        };
        let info = match self.driver.connect(address).info().await {
            Ok(info) => info,
            Err(DriverError::Auth) => {
                tracing::warn!(device = %from.ip(), "a meter refused the account's sign-in");
                return Outcome::Refused;
            }
            Err(e) => {
                tracing::warn!(device = %from.ip(), error = %e, "a device answered the scan but cannot be read");
                return Outcome::Skipped;
            }
        };
        if !self.driver.models().contains(&info.model.as_str()) {
            tracing::info!(device = %from.ip(), model = %info.model, "skipped: model not supported");
            return Outcome::Skipped;
        }
        let ip = discovery::ip(&message).map_or_else(|| from.ip().to_string(), String::from);
        Outcome::Found(Found {
            mac: info.mac,
            ip,
            model: info.model,
        })
    }
}

enum Outcome {
    Found(Found),
    Refused,
    Skipped,
}

/// `ip` on the discovery port, or `ip:port`.
fn destination(target: &str) -> Result<SocketAddr, DriverError> {
    target
        .parse::<SocketAddr>()
        .or_else(|_| {
            target
                .parse::<IpAddr>()
                .map(|ip| SocketAddr::new(ip, discovery::PORT))
        })
        .map_err(|_| DriverError::Protocol("invalid IP address syntax".into()))
}

/// Where a probe for `destination` goes. macOS refuses to send to the limited broadcast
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

#[async_trait]
impl NetworkScanner for LanScanner {
    fn vendor(&self) -> &'static str {
        self.driver.vendor()
    }

    async fn scan(
        &self,
        target: &str,
        credentials: &Credentials,
        timeout: Duration,
    ) -> Result<Vec<Found>, DriverError> {
        let destination = destination(target)?;
        let any = if destination.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = UdpSocket::bind(any)
            .await
            .map_err(|e| DriverError::Protocol(e.to_string()))?;
        socket
            .set_broadcast(true)
            .map_err(|e| DriverError::Protocol(e.to_string()))?;
        let mut serial = [0u8; 4];
        rand::fill(&mut serial);
        let probe = discovery::probe(u32::from_be_bytes(serial));

        let deadline = Instant::now() + Duration::from_secs(timeout.as_secs().clamp(1, 60));
        let mut next_probe = Instant::now();
        let mut seen = HashSet::new();
        let mut logins = FuturesUnordered::new();
        let mut outcomes = Vec::new();
        let mut buf = vec![0u8; 4096];
        loop {
            tokio::select! {
                _ = sleep_until(deadline) => break,
                _ = sleep_until(next_probe) => {
                    // A failed send never counts as a refusal; the next one may get through.
                    for to in destinations(destination) {
                        let _ = socket.send_to(&probe, to).await;
                    }
                    next_probe += PROBE_INTERVAL;
                }
                Some(outcome) = logins.next() => outcomes.push(outcome),
                received = socket.recv_from(&mut buf) => {
                    let Ok((n, from)) = received else { continue };
                    if !seen.insert(from) {
                        continue;
                    }
                    let message = discovery::parse_reply(&buf[..n]);
                    logins.push(self.examine(from, message, credentials));
                    let answered = if destination.port() == discovery::PORT {
                        from.ip() == destination.ip()
                    } else {
                        from == destination
                    };
                    if answered {
                        break;
                    }
                }
            }
        }
        outcomes.extend(logins.collect::<Vec<_>>().await);

        let refused = outcomes.iter().any(|o| matches!(o, Outcome::Refused));
        let found: Vec<Found> = outcomes
            .into_iter()
            .filter_map(|o| match o {
                Outcome::Found(found) => Some(found),
                _ => None,
            })
            .collect();
        if found.is_empty() && refused {
            return Err(DriverError::Auth);
        }
        Ok(found)
    }
}
