//! Finds Shelly meters: one mDNS question on each network interface, then `GET /shelly` of
//! whoever answers. Neither needs a sign-in, and none is sent.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use nix::net::if_::InterfaceFlags;
use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until};

use super::models::About;
use super::{Ask, DRIVER, json};
use crate::services::meter_finder::{Found, Identified, MeterFinder};
use crate::support::lan_http::HttpError;

const MDNS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(224, 0, 0, 251)), 5353);
const HTTP: u16 = 80;
const ASK_AGAIN: Duration = Duration::from_secs(2);
/// The first generation knows only the second name.
const SERVICES: [&str; 2] = ["_shelly", "_http"];
const MARK: &[u8] = b"shelly";

pub struct ShellyFinder {
    network: SocketAddr,
    port: u16,
}

impl Default for ShellyFinder {
    fn default() -> Self {
        Self::on(MDNS, HTTP)
    }
}

impl ShellyFinder {
    /// A finder that asks at `network` in place of the whole network, for meters whose web
    /// server is at `port`.
    pub fn on(network: SocketAddr, port: u16) -> Self {
        Self { network, port }
    }

    /// `ip` as the driver reaches it.
    fn host(&self, ip: IpAddr) -> String {
        if self.port == HTTP {
            ip.to_string()
        } else {
            SocketAddr::new(ip, self.port).to_string()
        }
    }
}

#[async_trait]
impl MeterFinder for ShellyFinder {
    fn driver(&self) -> &'static str {
        DRIVER
    }

    async fn scan(&self, time: Duration) -> Vec<Found> {
        let deadline = Instant::now() + time;
        let (tell, mut told) = mpsc::unbounded_channel();
        let mut listening = JoinSet::new();
        for socket in sockets(self.network) {
            listening.spawn(listen(socket, self.network, tell.clone()));
        }

        let mut seen = HashSet::new();
        let mut asked = FuturesUnordered::new();
        let mut found = Vec::new();
        loop {
            tokio::select! {
                _ = sleep_until(deadline) => return found,
                Some(ip) = told.recv() => {
                    if seen.insert(ip) {
                        let left = deadline.duration_since(Instant::now());
                        asked.push(about(self.host(ip), left));
                    }
                }
                Some(answer) = asked.next() => {
                    if let Identified::Found(meter) = answer {
                        found.push(meter);
                    }
                }
            }
        }
    }

    async fn identify(&self, ip: &str, time: Duration) -> Identified {
        if let Ok(ip) = ip.parse::<IpAddr>() {
            return about(self.host(ip), time).await;
        }
        match ip.parse::<SocketAddr>() {
            Ok(at) => about(at.to_string(), time).await,
            Err(_) => Identified::Nothing,
        }
    }
}

/// What is at `host`. An address that takes or refuses the connection has something.
async fn about(host: String, time: Duration) -> Identified {
    let reply = match Ask::About.send(&host, None, time).await {
        Ok(reply) => reply,
        Err(HttpError::Connect | HttpError::ConnectTimeout) => return Identified::Nothing,
        Err(_) => return Identified::SomethingElse,
    };
    let told = json(&reply.body).and_then(|answer| About::parse(&answer));
    match told {
        Ok(about) if reply.ok() => Identified::Found(Found {
            what: about.what(),
            mac: about.mac,
            ip: host,
            name: about.name,
            asks_password: about.asks_password,
        }),
        _ => Identified::SomethingElse,
    }
}

/// Asks at `network` again and again, and tells the address of each Shelly that answers.
async fn listen(socket: UdpSocket, network: SocketAddr, tell: mpsc::UnboundedSender<IpAddr>) {
    let question = question();
    let mut next = Instant::now();
    let mut buf = vec![0u8; 9000];
    loop {
        tokio::select! {
            _ = sleep_until(next) => {
                // A send that fails is no answer; the next one may get through.
                let _ = socket.send_to(&question, network).await;
                next += ASK_AGAIN;
            }
            received = socket.recv_from(&mut buf) => {
                let Ok((n, from)) = received else { continue };
                if is_near(from.ip()) && is_shelly(&buf[..n]) && tell.send(from.ip()).is_err() {
                    return;
                }
            }
        }
    }
}

fn is_shelly(answer: &[u8]) -> bool {
    answer
        .windows(MARK.len())
        .any(|w| w.eq_ignore_ascii_case(MARK))
}

/// Whether an answer comes from the shop's own network. Nobody else is ever asked.
fn is_near(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_link_local() || ip.is_loopback(),
        IpAddr::V6(_) => false,
    }
}

/// One mDNS question for each of [`SERVICES`]. It is sent from a port of its own, so each
/// answer comes back to that port alone (RFC 6762, 6.7).
fn question() -> Vec<u8> {
    const POINTER: [u8; 2] = [0, 12];
    const INTERNET: [u8; 2] = [0, 1];
    let mut packet = vec![0u8; 12];
    packet[5] = SERVICES.len() as u8;
    for service in SERVICES {
        for label in [service, "_tcp", "local"] {
            packet.push(label.len() as u8);
            packet.extend_from_slice(label.as_bytes());
        }
        packet.push(0);
        packet.extend_from_slice(&POINTER);
        packet.extend_from_slice(&INTERNET);
    }
    packet
}

/// The sockets that reach `network`: for a group, one on each interface.
fn sockets(network: SocketAddr) -> Vec<UdpSocket> {
    let from = if network.ip().is_multicast() {
        interfaces()
    } else {
        vec![Ipv4Addr::UNSPECIFIED]
    };
    from.into_iter()
        .filter_map(|ip| {
            let socket = socket_on(ip);
            socket
                .inspect_err(|e| tracing::warn!(error = %e, %ip, "cannot ask for Shelly meters"))
                .ok()
        })
        .collect()
}

fn interfaces() -> Vec<Ipv4Addr> {
    let without = InterfaceFlags::IFF_LOOPBACK | InterfaceFlags::IFF_POINTOPOINT;
    let with = InterfaceFlags::IFF_UP | InterfaceFlags::IFF_MULTICAST;
    let all = nix::ifaddrs::getifaddrs().into_iter().flatten();
    all.filter(|i| i.flags.contains(with) && !i.flags.intersects(without))
        .filter_map(|i| Some(i.address?.as_sockaddr_in()?.ip()))
        .collect()
}

fn socket_on(ip: Ipv4Addr) -> io::Result<UdpSocket> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_nonblocking(true)?;
    if !ip.is_unspecified() {
        socket.set_multicast_if_v4(&ip)?;
    }
    socket.bind(&SocketAddrV4::new(ip, 0).into())?;
    UdpSocket::from_std(socket.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_asks_for_both_services() {
        let expected = b"\0\0\0\0\0\x02\0\0\0\0\0\0\
            \x07_shelly\x04_tcp\x05local\0\0\x0c\0\x01\
            \x05_http\x04_tcp\x05local\0\0\x0c\0\x01";
        assert_eq!(question(), expected);
    }

    #[test]
    fn only_a_shelly_of_the_own_network_is_asked() {
        assert!(is_shelly(b"\x0cShellyPlus1PM") && !is_shelly(b"\x07printer"));
        for (ip, near) in [
            ("10.0.0.5", true),
            ("172.27.50.9", true),
            ("8.8.8.8", false),
        ] {
            assert_eq!(is_near(ip.parse().unwrap()), near, "{ip}");
        }
    }

    #[test]
    fn a_meter_at_the_usual_port_is_known_by_its_ip_alone() {
        let ip = "10.0.0.5".parse().unwrap();
        assert_eq!(ShellyFinder::default().host(ip), "10.0.0.5");
        assert_eq!(ShellyFinder::on(MDNS, 8080).host(ip), "10.0.0.5:8080");
    }
}
