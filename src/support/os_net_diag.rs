//! The operating system's view of a failed poll, a port of `labs/netcheck.py` (001 research R6).
//! Checks are local and cheap: the server's route to the meter, its default gateway, a ping of the
//! router, then a ping and a TCP 80 probe of the meter. Commands run behind [`Runner`] so tests
//! can script them.

use std::net::{Ipv4Addr, UdpSocket};
use std::time::Duration;

use async_trait::async_trait;

use crate::services::net_diag::{Diagnosis, NetDiag};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmdOutput {
    pub success: bool,
    pub stdout: String,
}

/// The operating system, as far as the diagnoser cares.
#[async_trait]
pub trait Runner: Send + Sync + 'static {
    /// Runs a program; None if it could not be started or timed out.
    async fn run(&self, program: &str, args: &[&str]) -> Option<CmdOutput>;
    async fn read_file(&self, path: &str) -> Option<String>;
    /// True if a TCP connection to `ip:port` opens.
    async fn tcp_probe(&self, ip: &str, port: u16) -> bool;
    /// The source address the server would use to reach `ip`, or None without a route.
    fn local_ip_for(&self, ip: &str) -> Option<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Linux,
}

impl Os {
    pub fn current() -> Self {
        if cfg!(target_os = "linux") {
            Self::Linux
        } else {
            Self::MacOs
        }
    }
}

pub struct OsNetDiag<R> {
    runner: R,
    os: Os,
}

impl<R: Runner> OsNetDiag<R> {
    pub fn new(runner: R, os: Os) -> Self {
        Self { runner, os }
    }

    async fn gateway(&self) -> Option<String> {
        match self.os {
            Os::MacOs => {
                let out = self.runner.run("route", &["-n", "get", "default"]).await?;
                parse_macos_gateway(&out.stdout)
            }
            Os::Linux => parse_linux_gateway(&self.runner.read_file("/proc/net/route").await?),
        }
    }

    async fn ping(&self, ip: &str) -> bool {
        let args: &[&str] = match self.os {
            Os::MacOs => &["-c", "1", "-t", "2", ip],
            Os::Linux => &["-c", "1", "-W", "2", ip],
        };
        self.runner
            .run("ping", args)
            .await
            .is_some_and(|o| ping_ok(&o))
    }
}

impl OsNetDiag<SystemRunner> {
    /// The diagnoser for this machine.
    pub fn system() -> Self {
        Self::new(SystemRunner, Os::current())
    }
}

#[async_trait]
impl<R: Runner> NetDiag for OsNetDiag<R> {
    async fn diagnose(&self, meter_ip: Option<&str>) -> Diagnosis {
        if let Some(ip) = meter_ip
            && self.runner.local_ip_for(ip).is_none()
        {
            return Diagnosis::ServerOffline(format!("server has no network route to {ip}"));
        }
        let Some(gw) = self.gateway().await else {
            return Diagnosis::ServerOffline("server has no default gateway".into());
        };
        if !self.ping(&gw).await {
            return Diagnosis::RouterUnreachable(format!(
                "server could not reach its router {gw} (server network or router down)"
            ));
        }
        let Some(ip) = meter_ip else {
            return Diagnosis::MeterUnreachable(format!(
                "router {gw} answered; the meter's address is not known"
            ));
        };
        if self.ping(ip).await || self.runner.tcp_probe(ip, 80).await {
            return Diagnosis::MeterAnswers(format!("meter {ip} answers but its API failed"));
        }
        Diagnosis::MeterUnreachable(format!(
            "router {gw} answered, meter {ip} did not (meter unpowered or off Wi-Fi)"
        ))
    }
}

/// `gateway: 192.168.1.1` from `route -n get default`.
pub fn parse_macos_gateway(out: &str) -> Option<String> {
    out.lines()
        .filter_map(|l| l.trim().strip_prefix("gateway:"))
        .map(str::trim)
        .find(|g| !g.is_empty())
        .map(str::to_string)
}

/// The default route's gateway from `/proc/net/route` (hex, little-endian).
pub fn parse_linux_gateway(table: &str) -> Option<String> {
    table.lines().skip(1).find_map(|l| {
        let cols: Vec<&str> = l.split_whitespace().collect();
        if cols.get(1) != Some(&"00000000") {
            return None;
        }
        let gw = u32::from_str_radix(cols.get(2)?, 16).ok()?;
        (gw != 0).then(|| Ipv4Addr::from(gw.swap_bytes()).to_string())
    })
}

/// True when ping exited cleanly and got at least one reply (macOS `1 packets received`, Linux
/// `1 received`).
pub fn ping_ok(out: &CmdOutput) -> bool {
    out.success
        && out
            .stdout
            .split([',', '\n'])
            .find(|part| part.contains("received"))
            .and_then(|part| part.split_whitespace().next()?.parse::<u32>().ok())
            .is_some_and(|n| n > 0)
}

/// Runs real commands with a short timeout.
pub struct SystemRunner;

const COMMAND_TIMEOUT: Duration = Duration::from_secs(4);
const TCP_TIMEOUT: Duration = Duration::from_secs(2);

#[async_trait]
impl Runner for SystemRunner {
    async fn run(&self, program: &str, args: &[&str]) -> Option<CmdOutput> {
        let child = tokio::process::Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true)
            .output();
        let out = tokio::time::timeout(COMMAND_TIMEOUT, child)
            .await
            .ok()?
            .ok()?;
        Some(CmdOutput {
            success: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        })
    }

    async fn read_file(&self, path: &str) -> Option<String> {
        tokio::fs::read_to_string(path).await.ok()
    }

    async fn tcp_probe(&self, ip: &str, port: u16) -> bool {
        let connect = tokio::net::TcpStream::connect((ip, port));
        matches!(tokio::time::timeout(TCP_TIMEOUT, connect).await, Ok(Ok(_)))
    }

    /// A connected UDP socket picks a source address without sending anything.
    fn local_ip_for(&self, ip: &str) -> Option<String> {
        let s = UdpSocket::bind("0.0.0.0:0").ok()?;
        s.connect((ip, 80)).ok()?;
        let local = s.local_addr().ok()?.ip();
        (!local.is_unspecified()).then(|| local.to_string())
    }
}
