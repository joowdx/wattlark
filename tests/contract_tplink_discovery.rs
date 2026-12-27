//! What the finder of Tapo meters sends and reads, against the vectors.

use crate::tplink_meter;

use app::support::tplink::discovery::{self, AuthProtocol};
use serde_json::Value;
use tplink_meter::{hex, klap_vectors};

#[test]
fn discovery_datagrams_match_the_vectors() {
    let v = &klap_vectors()["discovery"];
    assert_eq!(discovery::probe(0x1234_5678), hex(&v["probe"]));
    for (reply, json, protocol) in [
        ("klap_reply", "klap_reply_json", AuthProtocol::Klap),
        ("tpap_reply", "tpap_reply_json", AuthProtocol::Tpap),
    ] {
        let message = discovery::parse_reply(&hex(&v[reply])).unwrap();
        assert_eq!(message, v[json], "{reply}");
        assert_eq!(discovery::auth_protocol(&message), protocol, "{reply}");
        assert_eq!(discovery::http_port(&message), Some(80), "{reply}");
    }
    assert_eq!(discovery::parse_reply(b"not a datagram"), None::<Value>);
}

/// macOS refuses the limited broadcast, so a whole-network probe also goes to each interface's
/// own broadcast address; a unicast probe goes only to its address.
#[test]
fn whole_network_probe_also_goes_to_each_interface_broadcast() {
    use app::support::tplink::destinations;
    use std::net::{Ipv4Addr, SocketAddr};

    let unicast: SocketAddr = "192.168.1.50:20002".parse().unwrap();
    assert_eq!(destinations(unicast), [unicast]);

    let limited = SocketAddr::from((Ipv4Addr::BROADCAST, discovery::PORT));
    let all = destinations(limited);
    assert_eq!(all[0], limited);
    let interfaces: Vec<_> = nix::ifaddrs::getifaddrs()
        .unwrap()
        .filter_map(|i| i.broadcast?.as_sockaddr_in().map(|b| b.ip()))
        .filter(|ip| !ip.is_loopback())
        .collect();
    for ip in interfaces {
        assert!(
            all.contains(&SocketAddr::from((ip, discovery::PORT))),
            "{ip}: {all:?}"
        );
    }
    assert!(all.iter().all(|a| a.port() == discovery::PORT));
}
