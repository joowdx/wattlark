use serde::Serialize;

use crate::models::{Reading, ReadingMinute};

/// `{ts_ms, power_w, voltage_v|null, current_a|null, relay_on|null}` (001 http-api.md).
#[derive(Debug, Clone, Serialize)]
pub struct ReadingResource {
    pub ts_ms: i64,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub relay_on: Option<bool>,
}

impl From<Reading> for ReadingResource {
    fn from(r: Reading) -> Self {
        Self {
            ts_ms: r.ts_ms,
            power_w: r.power_w,
            voltage_v: r.voltage_v,
            current_a: r.current_a,
            relay_on: r.relay_on,
        }
    }
}

/// A minute summary, served once the raw readings may have been pruned.
#[derive(Debug, Clone, Serialize)]
pub struct ReadingMinuteResource {
    pub minute_ms: i64,
    pub samples: i64,
    pub power_avg_w: f64,
    pub power_min_w: f64,
    pub power_max_w: f64,
    pub voltage_avg_v: Option<f64>,
    pub current_avg_a: Option<f64>,
    pub energy_wh: f64,
    pub relay_off_any: Option<bool>,
}

impl From<ReadingMinute> for ReadingMinuteResource {
    fn from(m: ReadingMinute) -> Self {
        Self {
            minute_ms: m.minute_ms,
            samples: m.samples,
            power_avg_w: m.power_avg_w,
            power_min_w: m.power_min_w,
            power_max_w: m.power_max_w,
            voltage_avg_v: m.voltage_avg_v,
            current_avg_a: m.current_avg_a,
            energy_wh: m.energy_wh,
            relay_off_any: m.relay_off_any,
        }
    }
}
