//! The networks around this computer: its own interfaces, and which routers answer a ping. The ping
//! goes through a datagram socket, which needs no rights on macOS and most Linux systems; where it
//! is refused, a TCP connection takes its place.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;
use nix::net::if_::InterfaceFlags;
use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::{TcpStream, UdpSocket};
use tokio::time::{Instant, sleep, timeout, timeout_at};

use crate::services::network_probe::NetworkProbe;
use crate::support::Network;

/// A ping can be lost, so each address gets two.
const ROUNDS: usize = 2;
const ROUND: Duration = Duration::from_millis(700);
/// So many go out at once, and then a pause: a full queue drops the rest.
const BURST: usize = 64;
const PAUSE: Duration = Duration::from_millis(10);
const CONNECT: Duration = Duration::from_millis(500);
const WEB: u16 = 80;

const ECHO_REQUEST: u8 = 8;
const ECHO_REPLY: u8 = 0;

pub struct OsNetworks;

#[async_trait]
impl NetworkProbe for OsNetworks {
    fn own(&self) -> Vec<Network> {
        let with = InterfaceFlags::IFF_UP | InterfaceFlags::IFF_RUNNING;
        let without = InterfaceFlags::IFF_LOOPBACK | InterfaceFlags::IFF_POINTOPOINT;
        let mut own = Vec::new();
        let interfaces = nix::ifaddrs::getifaddrs().into_iter().flatten();
        for i in interfaces.filter(|i| i.flags.contains(with) && !i.flags.intersects(without)) {
            let ip = i.address.as_ref().and_then(|a| a.as_sockaddr_in());
            if let Some(network) = ip.and_then(|ip| Network::of(ip.ip()))
                && !own.contains(&network)
            {
                own.push(network);
            }
        }
        own
    }

    async fn answering(&self, addresses: &[Ipv4Addr]) -> Vec<Ipv4Addr> {
        match ping(addresses).await {
            Ok(answering) => answering,
            Err(e) => {
                tracing::warn!(error = %e, "cannot ping; trying connections");
                connect(addresses).await
            }
        }
    }
}

async fn ping(addresses: &[Ipv4Addr]) -> io::Result<Vec<Ipv4Addr>> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::ICMPV4))?;
    socket.set_nonblocking(true)?;
    let socket = UdpSocket::from_std(socket.into())?;
    let deadline = Instant::now() + ROUND * ROUNDS as u32;
    let ask = async {
        for round in 0..ROUNDS {
            let next = Instant::now() + ROUND;
            for burst in addresses.chunks(BURST) {
                for ip in burst {
                    // No route is no answer.
                    let to = SocketAddr::new(IpAddr::V4(*ip), 0);
                    let _ = socket.send_to(&echo_request(round as u16), to).await;
                }
                sleep(PAUSE).await;
            }
            tokio::time::sleep_until(next).await;
        }
    };
    let asked: HashSet<_> = addresses.iter().copied().collect();
    let listen = async {
        let mut answered = HashSet::new();
        let mut buf = [0u8; 512];
        while let Ok(received) = timeout_at(deadline, socket.recv_from(&mut buf)).await {
            let Ok((n, from)) = received else { continue };
            if let IpAddr::V4(ip) = from.ip()
                && asked.contains(&ip)
                && is_reply(&buf[..n])
            {
                answered.insert(ip);
            }
        }
        answered
    };
    let ((), answered) = tokio::join!(ask, listen);
    let answering = addresses.iter().filter(|ip| answered.contains(ip));
    Ok(answering.copied().collect())
}

/// A refused connection is an answer too.
async fn connect(addresses: &[Ipv4Addr]) -> Vec<Ipv4Addr> {
    // Owned, or the compiler cannot tell that the future is Send.
    let all = addresses.to_vec();
    let tries = all.into_iter().map(|ip| async move {
        let opened = timeout(CONNECT, TcpStream::connect((ip, WEB))).await;
        let answers = match opened {
            Ok(Ok(_)) => true,
            Ok(Err(e)) => e.kind() == io::ErrorKind::ConnectionRefused,
            Err(_) => false,
        };
        answers.then_some(ip)
    });
    let answers = futures::stream::iter(tries).buffered(BURST);
    answers.filter_map(async |ip| ip).collect().await
}

fn echo_request(sequence: u16) -> [u8; 8] {
    let [high, low] = sequence.to_be_bytes();
    let mut message = [ECHO_REQUEST, 0, 0, 0, 0, 0, high, low];
    let sum: u32 = message
        .chunks(2)
        .map(|pair| u32::from(u16::from_be_bytes([pair[0], pair[1]])))
        .sum();
    let folded = (sum & 0xffff) + (sum >> 16);
    [message[2], message[3]] = (!(folded as u16)).to_be_bytes();
    message
}

/// macOS gives the IP header before the message, Linux does not.
fn is_reply(packet: &[u8]) -> bool {
    let header = match packet.first() {
        Some(first) if first >> 4 == 4 => usize::from(first & 0x0f) * 4,
        _ => 0,
    };
    packet.len() >= header + 8 && packet[header] == ECHO_REPLY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_is_known_with_and_without_its_ip_header() {
        let reply = [ECHO_REPLY, 0, 0, 0, 0, 0, 0, 0];
        let mut with_header = vec![0x45; 20];
        with_header.extend(reply);
        assert!(is_reply(&reply) && is_reply(&with_header));
        let unreachable = [3, 1, 0, 0, 0, 0, 0, 0];
        assert!(!is_reply(&unreachable) && !is_reply(&[]) && !is_reply(&[0x45]));
    }

    #[test]
    fn a_request_has_the_checksum_that_the_system_may_not_add() {
        assert_eq!(echo_request(1), [8, 0, 0xf7, 0xfe, 0, 0, 0, 1]);
    }

    #[tokio::test]
    async fn this_computer_answers_a_connection() {
        // Not by ping: a firewall may leave this computer's own unanswered.
        let this = [Ipv4Addr::LOCALHOST];
        assert_eq!(connect(&this).await, this);
    }
}
