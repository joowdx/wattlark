//! f001 T044: the OS diagnoser with a fake command runner (research.md R6).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::services::net_diag::{Diagnosis, NetDiag};
use app::support::os_net_diag::{
    CmdOutput, Os, OsNetDiag, Runner, parse_linux_gateway, parse_macos_gateway, ping_ok,
};
use async_trait::async_trait;

const ROUTE_MACOS: &str = "   route to: default
destination: default
       mask: default
    gateway: 192.168.1.1
  interface: en0
      flags: <UP,GATEWAY,DONE,STATIC,PRCLONING,GLOBAL>
 recvpipe  sendpipe  ssthresh  rtt,msec    rttvar  hopcount      mtu     expire
       0         0         0         0         0         0      1500         0
";

const ROUTE_MACOS_NONE: &str = "route: writing to routing socket: not in table\n";

const PROC_NET_ROUTE: &str =
    "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT
wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0
wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0
";

const PROC_NET_ROUTE_NO_DEFAULT: &str =
    "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT
wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0
";

const PING_MACOS_OK: &str = "PING 192.168.1.1 (192.168.1.1): 56 data bytes
64 bytes from 192.168.1.1: icmp_seq=0 ttl=64 time=3.021 ms

--- 192.168.1.1 ping statistics ---
1 packets transmitted, 1 packets received, 0.0% packet loss
round-trip min/avg/max/stddev = 3.021/3.021/3.021/0.000 ms
";

const PING_MACOS_LOST: &str = "PING 192.168.1.50 (192.168.1.50): 56 data bytes

--- 192.168.1.50 ping statistics ---
1 packets transmitted, 0 packets received, 100.0% packet loss
";

const PING_LINUX_OK: &str = "PING 192.168.1.1 (192.168.1.1) 56(84) bytes of data.
64 bytes from 192.168.1.1: icmp_seq=1 ttl=64 time=1.84 ms

--- 192.168.1.1 ping statistics ---
1 packets transmitted, 1 received, 0% packet loss, time 0ms
rtt min/avg/max/mdev = 1.842/1.842/1.842/0.000 ms
";

const PING_LINUX_LOST: &str = "PING 192.168.1.50 (192.168.1.50) 56(84) bytes of data.

--- 192.168.1.50 ping statistics ---
1 packets transmitted, 0 received, 100% packet loss, time 0ms
";

fn out(success: bool, stdout: &str) -> CmdOutput {
    CmdOutput {
        success,
        stdout: stdout.into(),
    }
}

#[test]
fn default_gateway_from_route_output() {
    assert_eq!(
        parse_macos_gateway(ROUTE_MACOS).as_deref(),
        Some("192.168.1.1")
    );
    assert_eq!(parse_macos_gateway(ROUTE_MACOS_NONE), None);
    assert_eq!(
        parse_linux_gateway(PROC_NET_ROUTE).as_deref(),
        Some("192.168.1.1")
    );
    assert_eq!(parse_linux_gateway(PROC_NET_ROUTE_NO_DEFAULT), None);
    assert_eq!(parse_linux_gateway(""), None);
}

#[test]
fn ping_success_and_failure() {
    assert!(ping_ok(&out(true, PING_MACOS_OK)));
    assert!(ping_ok(&out(true, PING_LINUX_OK)));
    assert!(!ping_ok(&out(false, PING_MACOS_LOST)));
    assert!(!ping_ok(&out(false, PING_LINUX_LOST)));
    // A zero exit with nothing received is still a failure.
    assert!(!ping_ok(&out(true, PING_LINUX_LOST)));
    assert!(!ping_ok(&out(false, "")));
}

/// Scripted runner: answers by command line; records what was asked.
#[derive(Clone, Default)]
struct FakeRunner {
    cmds: Arc<Mutex<HashMap<String, CmdOutput>>>,
    files: Arc<Mutex<HashMap<String, String>>>,
    tcp_open: Arc<Mutex<Vec<String>>>,
    local_ip: Arc<Mutex<Option<String>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl FakeRunner {
    fn cmd(self, line: &str, o: CmdOutput) -> Self {
        self.cmds.lock().unwrap().insert(line.into(), o);
        self
    }
    fn file(self, path: &str, text: &str) -> Self {
        self.files.lock().unwrap().insert(path.into(), text.into());
        self
    }
    fn tcp(self, ip: &str) -> Self {
        self.tcp_open.lock().unwrap().push(ip.into());
        self
    }
    fn local(self, ip: Option<&str>) -> Self {
        *self.local_ip.lock().unwrap() = ip.map(Into::into);
        self
    }
    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

#[async_trait]
impl Runner for FakeRunner {
    async fn run(&self, program: &str, args: &[&str]) -> Option<CmdOutput> {
        let line = std::iter::once(program)
            .chain(args.iter().copied())
            .collect::<Vec<_>>()
            .join(" ");
        self.asked.lock().unwrap().push(line.clone());
        self.cmds.lock().unwrap().get(&line).cloned()
    }

    async fn read_file(&self, path: &str) -> Option<String> {
        self.asked.lock().unwrap().push(format!("read {path}"));
        self.files.lock().unwrap().get(path).cloned()
    }

    async fn tcp_probe(&self, ip: &str, port: u16) -> bool {
        self.asked.lock().unwrap().push(format!("tcp {ip}:{port}"));
        self.tcp_open.lock().unwrap().iter().any(|i| i == ip)
    }

    fn local_ip_for(&self, _ip: &str) -> Option<String> {
        self.local_ip.lock().unwrap().clone()
    }
}

const METER: &str = "192.168.1.50";
const GW: &str = "192.168.1.1";

fn mac_ping(ip: &str) -> String {
    format!("ping -c 1 -t 2 {ip}")
}

fn linux_ping(ip: &str) -> String {
    format!("ping -c 1 -W 2 {ip}")
}

fn macos() -> FakeRunner {
    FakeRunner::default()
        .local(Some("192.168.1.20"))
        .cmd("route -n get default", out(true, ROUTE_MACOS))
}

fn cause(d: &Diagnosis) -> &'static str {
    match d {
        Diagnosis::ServerOffline(_) => "server_offline",
        Diagnosis::RouterUnreachable(_) => "router_unreachable",
        Diagnosis::MeterUnreachable(_) => "meter_unreachable",
        Diagnosis::MeterAnswers(_) => "meter_error",
    }
}

#[tokio::test]
async fn no_route_to_the_meter_is_server_offline_and_nothing_is_pinged() {
    let r = macos().local(None);
    let d = OsNetDiag::new(r.clone(), Os::MacOs)
        .diagnose(Some(METER))
        .await;
    assert_eq!(cause(&d), "server_offline");
    assert!(r.asked().is_empty(), "asked {:?}", r.asked());
}

#[tokio::test]
async fn no_default_gateway_is_server_offline() {
    let r = FakeRunner::default()
        .local(Some("192.168.1.20"))
        .cmd("route -n get default", out(false, ROUTE_MACOS_NONE));
    let d = OsNetDiag::new(r, Os::MacOs).diagnose(Some(METER)).await;
    assert_eq!(cause(&d), "server_offline");
}

#[tokio::test]
async fn silent_router_is_router_unreachable_and_the_meter_is_not_tried() {
    let r = macos().cmd(&mac_ping(GW), out(false, PING_MACOS_LOST));
    let d = OsNetDiag::new(r.clone(), Os::MacOs)
        .diagnose(Some(METER))
        .await;
    assert_eq!(cause(&d), "router_unreachable");
    let Diagnosis::RouterUnreachable(detail) = &d else {
        unreachable!()
    };
    assert!(detail.contains(GW), "{detail}");
    assert!(
        !r.asked().iter().any(|a| a.contains(METER)),
        "{:?}",
        r.asked()
    );
}

#[tokio::test]
async fn silent_meter_behind_a_live_router_is_meter_unreachable() {
    let r = macos()
        .cmd(&mac_ping(GW), out(true, PING_MACOS_OK))
        .cmd(&mac_ping(METER), out(false, PING_MACOS_LOST));
    let d = OsNetDiag::new(r.clone(), Os::MacOs)
        .diagnose(Some(METER))
        .await;
    assert_eq!(cause(&d), "meter_unreachable");
    assert!(
        r.asked().contains(&format!("tcp {METER}:80")),
        "TCP 80 tried too"
    );
}

#[tokio::test]
async fn meter_answering_ping_or_tcp_is_meter_error() {
    let r = macos()
        .cmd(&mac_ping(GW), out(true, PING_MACOS_OK))
        .cmd(&mac_ping(METER), out(true, PING_MACOS_OK));
    let d = OsNetDiag::new(r, Os::MacOs).diagnose(Some(METER)).await;
    assert_eq!(cause(&d), "meter_error");

    // ICMP filtered, but the meter's web port answers.
    let r = macos()
        .cmd(&mac_ping(GW), out(true, PING_MACOS_OK))
        .cmd(&mac_ping(METER), out(false, PING_MACOS_LOST))
        .tcp(METER);
    let d = OsNetDiag::new(r, Os::MacOs).diagnose(Some(METER)).await;
    assert_eq!(cause(&d), "meter_error");
}

#[tokio::test]
async fn unknown_meter_address_stops_at_the_router() {
    let r = macos().cmd(&mac_ping(GW), out(true, PING_MACOS_OK));
    let d = OsNetDiag::new(r, Os::MacOs).diagnose(None).await;
    assert_eq!(cause(&d), "meter_unreachable");
}

#[tokio::test]
async fn linux_reads_proc_net_route_and_uses_linux_ping_flags() {
    let r = FakeRunner::default()
        .local(Some("192.168.1.20"))
        .file("/proc/net/route", PROC_NET_ROUTE)
        .cmd(&linux_ping(GW), out(true, PING_LINUX_OK))
        .cmd(&linux_ping(METER), out(false, PING_LINUX_LOST));
    let d = OsNetDiag::new(r.clone(), Os::Linux)
        .diagnose(Some(METER))
        .await;
    assert_eq!(cause(&d), "meter_unreachable");
    assert!(r.asked().contains(&"read /proc/net/route".to_string()));

    let r = FakeRunner::default()
        .local(Some("192.168.1.20"))
        .file("/proc/net/route", PROC_NET_ROUTE_NO_DEFAULT);
    let d = OsNetDiag::new(r, Os::Linux).diagnose(Some(METER)).await;
    assert_eq!(cause(&d), "server_offline");
}
