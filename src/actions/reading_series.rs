//! What a readings window draws and adds up (008 R3, R7): M4 points over the padded span, the
//! gaps seen between raw readings, and the window's energy, peak and count. Read-only.

use serde::Serialize;

use crate::models::Reading;
use crate::services::recorder::minutes::segment_ws;

/// About this many buckets per span, so a 12-hour window sends at most ~8,000 points.
const BUCKETS: i64 = 2000;

/// `[from_ms, to_ms)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Span {
    pub from_ms: i64,
    pub to_ms: i64,
}

/// data-model.md ReadingSeries.
#[derive(Debug, Serialize)]
pub struct ReadingSeries {
    pub from_ms: i64,
    pub to_ms: i64,
    pub bucket_ms: i64,
    pub points: Vec<(i64, f64)>,
    pub gaps: Vec<(i64, i64)>,
}

/// data-model.md WindowTotals.
#[derive(Debug, Serialize)]
pub struct WindowTotals {
    pub energy_wh: f64,
    pub peak_w: Option<f64>,
    pub count: i64,
}

/// The padded span ÷ 2,000, rounded up to a whole second, at least one second.
pub fn bucket_ms(padded: Span) -> i64 {
    let up = |n: i64, d: i64| (n + d - 1) / d;
    let raw = up((padded.to_ms - padded.from_ms).max(1), BUCKETS);
    up(raw, 1000) * 1000
}

/// One pass over `readings` (oldest first, all inside `padded`).
pub fn build(
    readings: &[Reading],
    window: Span,
    padded: Span,
    threshold_ms: i64,
) -> (ReadingSeries, WindowTotals) {
    let bucket = bucket_ms(padded);
    let mut points = Vec::new();
    let mut gaps = Vec::new();
    let mut energy_ws = 0.0;
    let mut peak_w: Option<f64> = None;
    let mut count = 0;
    let slot = |r: &Reading| (r.ts_ms - padded.from_ms).div_euclid(bucket);
    for chunk in readings.chunk_by(|a, b| slot(a) == slot(b)) {
        push_m4(chunk, &mut points);
    }
    for pair in readings.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if b.ts_ms - a.ts_ms > threshold_ms {
            gaps.push((a.ts_ms, b.ts_ms));
        }
        energy_ws += segment_ws(a, b, window.from_ms, window.to_ms);
    }
    for r in readings
        .iter()
        .filter(|r| (window.from_ms..window.to_ms).contains(&r.ts_ms))
    {
        count += 1;
        peak_w = Some(peak_w.map_or(r.power_w, |p| p.max(r.power_w)));
    }
    let series = ReadingSeries {
        from_ms: padded.from_ms,
        to_ms: padded.to_ms,
        bucket_ms: bucket,
        points,
        gaps,
    };
    let totals = WindowTotals {
        energy_wh: energy_ws / 3600.0,
        peak_w,
        count,
    };
    (series, totals)
}

/// The bucket's first, lowest, highest and last reading, each once, in time order.
fn push_m4(bucket: &[Reading], points: &mut Vec<(i64, f64)>) {
    let by_power = |pick: fn(f64, f64) -> bool| {
        (1..bucket.len()).fold(0, |best, i| {
            if pick(bucket[i].power_w, bucket[best].power_w) {
                i
            } else {
                best
            }
        })
    };
    let mut kept = [
        0,
        by_power(|a, b| a < b),
        by_power(|a, b| a > b),
        bucket.len() - 1,
    ];
    kept.sort_unstable();
    let mut last = None;
    for i in kept {
        if last != Some(i) {
            points.push((bucket[i].ts_ms, bucket[i].power_w));
            last = Some(i);
        }
    }
}
