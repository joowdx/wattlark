//! The load test of 001 (SC-002) with more than one maker: 20 meters, half of them Shellys and one of
//! those with three channels, and 5 that do not answer.

mod f001_recorder_common;
#[path = "f022_common/shelly.rs"]
mod shelly;
mod shelly_meter;

use f001_recorder_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::json;
use shelly::{Had, ShellyLan};

const PASSWORD: &str = "own-shelly-password-20";
const OF_EACH: usize = 10;
const TAPOS_GONE: usize = 2;
const SHELLYS_GONE: usize = 3;
const SECS: i64 = 600;
const WINDOW_MS: i64 = 2_000;

/// How many windows of 2 seconds from `start` have a reading of `machine`.
async fn filled(machine: Uuid, start: i64) -> i64 {
    let end = start + SECS * 1000;
    scalar(&format!(
        "SELECT count(DISTINCT (ts_ms - {start}) / {WINDOW_MS}) FROM readings
         WHERE machine_id = '{machine}' AND ts_ms >= {start} AND ts_ms < {end}"
    ))
    .await
}

#[laravel::test]
async fn twenty_meters_of_two_makers_five_unreachable(_app: Application) {
    let mut t = Rig::new().await;
    let lan = ShellyLan::join(&mut t).await;
    let shop = t.shop().await;
    let account = t.account(shop.id, TAPO_USERNAME, TAPO_PASSWORD).await;

    let mut tapos = Vec::new();
    for n in 0..OF_EACH {
        let (ip, mac) = (
            format!("192.168.1.{}", 100 + n),
            format!("AA:BB:CC:00:01:{n:02X}"),
        );
        t.add_meter(&ip, &mac).set(|s| s.power_w = 100.0);
        let machine = t.machine(&shop).await;
        let meter = t.register(shop.id, account, &mac, Some(machine)).await;
        meter.unwrap();
        tapos.push((ip, machine));
    }
    let mut shellys = Vec::new();
    for n in 0..OF_EACH {
        let three = n == OF_EACH - 1;
        let (file, model, channels) = if three {
            ("pro_3em_apart", "SPEM-003CEBEU", 3)
        } else {
            ("plus_1pm", "SNSW-001P16EU", 1)
        };
        let (ip, mac) = (
            format!("192.168.1.{}", 200 + n),
            format!("A8:42:A1:00:02:{n:02X}"),
        );
        let meter = lan.put(&ip, file, Some(PASSWORD)).await;
        meter.set_mac(&mac);
        meter.set_powers(&json!(100.0));
        let mut machines = Vec::new();
        for _ in 0..channels {
            machines.push(t.machine(&shop).await);
        }
        let had = Had {
            driver: "shelly",
            model,
            mac: &mac,
            ip: &ip,
            account: None,
            password: Some(PASSWORD),
        };
        had.on_each(&t, shop.id, &machines).await;
        shellys.push((meter, machines));
    }
    t.run_secs(3).await;

    for (ip, _) in &tapos[..TAPOS_GONE] {
        t.lan.remove(ip);
    }
    for (meter, _) in &shellys[..SHELLYS_GONE] {
        meter.set(|m| m.line = shelly_meter::Line::Gone);
    }
    let start = t.now();
    t.run_secs(SECS as u32).await;
    t.stop().await;

    let gone = tapos[..TAPOS_GONE].iter().map(|(_, machine)| *machine);
    let gone = gone.chain(shellys[..SHELLYS_GONE].iter().flat_map(|(_, m)| m.clone()));
    for machine in gone {
        assert!(filled(machine, start).await <= 1, "it does not answer");
    }
    let windows = SECS * 1000 / WINDOW_MS;
    let need = (windows * 95 + 99) / 100;
    let there = tapos[TAPOS_GONE..].iter().map(|(_, machine)| *machine);
    let there = there.chain(shellys[SHELLYS_GONE..].iter().flat_map(|(_, m)| m.clone()));
    let there: Vec<_> = there.collect();
    assert_eq!(
        there.len(),
        17,
        "15 meters, one of them with three channels"
    );
    for (n, machine) in there.into_iter().enumerate() {
        let filled = filled(machine, start).await;
        assert!(filled >= need, "machine {n}: {filled} of {windows} windows");
    }
}
