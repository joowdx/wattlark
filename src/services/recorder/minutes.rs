//! Minute summaries (001 data-model readings_minute), kept forever once raw readings are
//! pruned (FR-020). Pure.

use serde::{Deserialize, Serialize};

use crate::models::Reading;

pub const MINUTE_MS: i64 = 60_000;
/// Readings further apart than this are a gap: no energy is integrated across them (the gap
/// threshold, FR-022).
pub const MAX_SEGMENT_MS: i64 = 10_000;

/// One minute of a device's readings (data-model.md readings_minute), kept forever once the raw
/// readings are pruned (FR-020).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MinuteSummary {
    pub minute_ms: i64,
    pub samples: i64,
    pub power_avg_w: f64,
    pub power_min_w: f64,
    pub power_max_w: f64,
    pub voltage_avg_v: Option<f64>,
    pub current_avg_a: Option<f64>,
    /// Trapezoidal integral of power over the minute, in Wh.
    pub energy_wh: f64,
    /// None when no reading knew of a switch.
    pub relay_off_any: Option<bool>,
}

impl MinuteSummary {
    /// Start of the minute that holds `ts_ms`.
    pub fn minute_of(ts_ms: i64) -> i64 {
        ts_ms.div_euclid(MINUTE_MS) * MINUTE_MS
    }

    /// Summarises `readings` (time order, all inside the minute starting at `minute_ms`).
    /// `prev` and `next` are the device's readings just before and after the minute, if any:
    /// the segments that cross the minute's edges are split at the boundary, so the minutes of
    /// a series add up to the series' whole trapezoidal energy. None when `readings` is empty or
    /// holds a reading outside the minute.
    pub fn summarise(
        minute_ms: i64,
        prev: Option<&Reading>,
        readings: &[Reading],
        next: Option<&Reading>,
    ) -> Option<Self> {
        let end = minute_ms + MINUTE_MS;
        if readings.is_empty()
            || readings
                .iter()
                .any(|r| r.ts_ms < minute_ms || r.ts_ms >= end)
        {
            return None;
        }
        let n = readings.len() as f64;
        let avg = |f: fn(&Reading) -> Option<f64>| {
            let vals: Vec<f64> = readings.iter().filter_map(f).collect();
            (!vals.is_empty()).then(|| vals.iter().sum::<f64>() / vals.len() as f64)
        };
        let points = prev
            .filter(|p| p.ts_ms < minute_ms)
            .into_iter()
            .chain(readings)
            .chain(next.filter(|x| x.ts_ms >= end));
        let mut energy_ws = 0.0;
        let mut last: Option<&Reading> = None;
        for p in points {
            if let Some(a) = last {
                energy_ws += segment_ws(a, p, minute_ms, end);
            }
            last = Some(p);
        }
        Some(Self {
            minute_ms,
            samples: readings.len() as i64,
            power_avg_w: readings.iter().map(|r| r.power_w).sum::<f64>() / n,
            power_min_w: readings
                .iter()
                .map(|r| r.power_w)
                .fold(f64::INFINITY, f64::min),
            power_max_w: readings
                .iter()
                .map(|r| r.power_w)
                .fold(f64::NEG_INFINITY, f64::max),
            voltage_avg_v: avg(|r| r.voltage_v),
            current_avg_a: avg(|r| r.current_a),
            energy_wh: energy_ws / 3600.0,
            relay_off_any: readings
                .iter()
                .filter_map(|r| r.relay_on)
                .map(|on| !on)
                .max(),
        })
    }
}

/// Energy (W·s) of the linear segment a→b that lies inside [from, to).
pub(crate) fn segment_ws(a: &Reading, b: &Reading, from: i64, to: i64) -> f64 {
    let dt = b.ts_ms - a.ts_ms;
    if dt <= 0 || dt > MAX_SEGMENT_MS {
        return 0.0;
    }
    let (s, e) = (a.ts_ms.max(from), b.ts_ms.min(to));
    if e <= s {
        return 0.0;
    }
    let at = |t: i64| a.power_w + (b.power_w - a.power_w) * (t - a.ts_ms) as f64 / dt as f64;
    (at(s) + at(e)) / 2.0 * (e - s) as f64 / 1000.0
}
