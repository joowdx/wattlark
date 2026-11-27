//! Spike (T006): prove the `tapo` crate reads W, V, A, relay, on_time and MAC from a P110M,
//! that LAN discovery finds it, and how long one poll takes.
//!
//! ```text
//! cargo run -p wattlark-drivers --example probe -- <plug-ip> [--env-file labs/.env]
//! ```
//!
//! Prompts for the TP-Link login and password on the terminal, or reads `TAPO_USERNAME` and
//! `TAPO_PASSWORD` from the given env file. Neither is ever printed or taken from args.
//! Discovery is tried three ways: global broadcast, the plug's /24 broadcast, and unicast to the
//! plug itself (for a plug on another subnet).

use std::io::{self, BufRead, Write};
use std::process::Command;
use std::time::{Duration, Instant};

use tapo::{ApiClient, DiscoveryResult, StreamExt};

fn prompt(label: &str, hidden: bool) -> io::Result<String> {
    print!("{label}: ");
    io::stdout().flush()?;
    if hidden {
        let _ = Command::new("stty").arg("-echo").status();
    }
    let mut line = String::new();
    let read = io::stdin().lock().read_line(&mut line);
    if hidden {
        let _ = Command::new("stty").arg("echo").status();
        println!();
    }
    read?;
    Ok(line.trim_end_matches(['\r', '\n']).to_string())
}

/// `TAPO_USERNAME` and `TAPO_PASSWORD` from a KEY=VALUE file.
fn from_env_file(path: &str) -> io::Result<(String, String)> {
    let text = std::fs::read_to_string(path)?;
    let get = |key: &str| {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches(['"', '\'']).to_string())
            .next_back()
            .ok_or_else(|| io::Error::other(format!("{key} missing from {path}")))
    };
    Ok((get("TAPO_USERNAME")?, get("TAPO_PASSWORD")?))
}

fn broadcast_for(ip: &str) -> String {
    let mut parts: Vec<&str> = ip.split('.').collect();
    if parts.len() == 4 {
        parts[3] = "255";
    }
    parts.join(".")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: probe <plug-ip> [--env-file PATH]";
    let ip = args.first().ok_or(usage)?.clone();
    let env_file = match args.get(1).map(String::as_str) {
        Some("--env-file") => Some(args.get(2).ok_or(usage)?.clone()),
        Some(_) => return Err(usage.into()),
        None => None,
    };

    let (login, password) = match env_file {
        Some(path) => {
            println!("credentials from {path}");
            from_env_file(&path)?
        }
        None => (
            prompt("TP-Link login", false)?,
            prompt("TP-Link password", true)?,
        ),
    };
    let client = ApiClient::new(login, password).with_timeout(Duration::from_secs(3));

    for target in [
        "255.255.255.255".to_string(),
        broadcast_for(&ip),
        ip.clone(),
    ] {
        println!("== discovery to {target} (5 s)");
        let started = Instant::now();
        let mut found = match client.clone().discover_devices(target, 5).await {
            Ok(f) => f,
            Err(e) => {
                println!("discovery failed: {e}");
                continue;
            }
        };
        let mut n = 0;
        while let Some(item) = found.next().await {
            n += 1;
            match item {
                Ok(DiscoveryResult::PlugEnergyMonitoring { device_info, .. }) => println!(
                    "found {} ip={} model={} ({} ms)",
                    device_info.mac,
                    device_info.ip,
                    device_info.model,
                    started.elapsed().as_millis()
                ),
                Ok(other) => println!("found a non-energy device: {other:?}"),
                Err(e) => println!("discovery error: {e:?}"),
            }
        }
        println!("{n} answered");
    }

    println!("== polling {ip} once a second for 10 s");
    let handshake = Instant::now();
    let plug = client.p110(ip).await?;
    println!("handshake {} ms", handshake.elapsed().as_millis());
    println!(
        "{:>8} {:>7} {:>6} {:>5} {:>8} mac",
        "W", "V", "A", "relay", "on_time"
    );

    let mut polls = Vec::new();
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    for _ in 0..10 {
        tick.tick().await;
        let t = Instant::now();
        let meter = plug.get_energy_meter_data().await;
        let info = plug.get_device_info().await;
        let took = t.elapsed();
        polls.push(took);
        match (meter, info) {
            (Ok(m), Ok(i)) => println!(
                "{:>8.1} {:>7.1} {:>6.3} {:>5} {:>8} {} ({} ms)",
                m.power_mw as f64 / 1000.0,
                m.voltage_mv as f64 / 1000.0,
                m.current_ma as f64 / 1000.0,
                i.device_on,
                i.on_time,
                i.mac,
                took.as_millis()
            ),
            (m, i) => println!("poll failed: meter={:?} info={:?}", m.err(), i.err()),
        }
    }

    polls.sort();
    println!("median poll {} ms", polls[polls.len() / 2].as_millis());
    Ok(())
}
