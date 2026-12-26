//! The meters of a check server (022 contracts/meter-driver.md "On a check server"): nothing on
//! the network is asked, and their loads follow the clock. These logins open nothing real.

use std::sync::Arc;
use std::time::Duration;

use super::{FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_THREE_CHANNELS, FakeLan, MeterState};
use crate::services::Drivers;
use crate::support::now_ms;

pub const USERNAME: &str = "check@example.com";
pub const PASSWORD: &str = "check-account-1";
/// Of each meter that has a password of its own.
pub const OWN_PASSWORD: &str = "check-meter-1";

pub const THREE_CHANNELS: &str = "10.99.0.15";
pub const SOMETHING_ELSE: &str = "10.99.0.20";

/// Every load starts once in this time, so that a cycle is seen from start to end while one waits.
pub const PERIOD_MS: i64 = 7 * 60_000;

const STANDBY_W: f64 = 1.8;

#[derive(Clone, Copy)]
enum Load {
    Washer,
    Dryer,
    Nothing,
}
use Load::{Dryer, Nothing, Washer};

/// The loads of each meter by channel, and how many seconds after the period's start they start.
const LOADS: [(&str, i64, &[Load]); 5] = [
    ("10.99.0.11", 60, &[Washer]),
    ("10.99.0.12", 120, &[Dryer]),
    ("10.99.0.13", 200, &[Washer]),
    ("10.99.0.14", 300, &[Dryer]),
    (THREE_CHANNELS, 0, &[Washer, Dryer, Nothing]),
];

impl Load {
    /// Its power `t` seconds after its start.
    fn watts(self, t: i64) -> f64 {
        let ripple = 1.0 + ((t * 7919 % 97) as f64 / 97.0 - 0.5) * 0.12;
        match (self, t) {
            // The drum turns for six seconds and rests for six, then spins.
            (Washer, 0..180) if t % 12 < 6 => 240.0 * ripple,
            (Washer, 0..180) => 6.0,
            (Washer, 180..240) => 410.0 * ripple,
            // The heater comes on now and then over the motor.
            (Dryer, 0..200) if t % 90 < 30 => 790.0 * ripple,
            (Dryer, 0..200) => 290.0 * ripple,
            _ => STANDBY_W,
        }
    }
}

/// Only these meters, with loads that go on for as long as the server runs.
pub fn drivers() -> Drivers {
    let lan = FakeLan::new();
    place(&lan);
    let drivers = Drivers::new()
        .with_meters(Arc::new(lan.driver()))
        .with_finder(Arc::new(lan.finder()));
    laravel::task::spawn(async move {
        loop {
            follow(&lan, now_ms());
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    });
    drivers
}

/// Puts the meters on `lan`.
pub fn place(lan: &FakeLan) {
    let account = |n| MeterState::new(&mac(n), USERNAME, PASSWORD);
    let own = |model, n| MeterState::of(model, &mac(n), OWN_PASSWORD);
    for (ip, name, state) in [
        ("10.99.0.11", "Washer meter", account(1)),
        ("10.99.0.12", "Dryer meter", account(2)),
        ("10.99.0.13", "Washer switch", own(FAKE_OWN_PASSWORD, 3)),
        (
            "10.99.0.14",
            "Dryer meter",
            MeterState::of(FAKE_NO_SIGN_IN, &mac(4), ""),
        ),
        (THREE_CHANNELS, "Panel", own(FAKE_THREE_CHANNELS, 5)),
        ("10.99.0.16", "Too new", own("SIM-X9", 6)),
    ] {
        let name = Some(name.to_owned());
        lan.add(ip, MeterState { name, ..state });
    }
    lan.something_else(SOMETHING_ELSE);
}

fn mac(n: u8) -> String {
    format!("02:00:00:99:00:{n:02X}")
}

/// Gives every meter on `lan` the power that its loads take at `now_ms`.
pub fn follow(lan: &FakeLan, now_ms: i64) {
    for (ip, start_s, loads) in LOADS {
        let Some(meter) = lan.meter_at(ip) else {
            continue;
        };
        let t = (now_ms - start_s * 1000).rem_euclid(PERIOD_MS) / 1000;
        meter.set(|m| {
            for (channel, load) in m.channels.iter_mut().zip(loads) {
                channel.power_w = load.watts(t);
                channel.current_a = channel.voltage_v.map(|v| channel.power_w / v);
            }
        });
    }
}
