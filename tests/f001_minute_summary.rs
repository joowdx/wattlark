//! f001 T061: minute summaries (data-model.md readings_minute).

use app::models::Reading;
use app::services::recorder::minutes::{MAX_SEGMENT_MS, MINUTE_MS, MinuteSummary};
use laravel::str::Uuid;

const M: i64 = 1_700_000_040_000; // a minute boundary

fn r(ts: i64, w: f64) -> Reading {
    Reading {
        channel_id: Uuid::nil(),
        ts_ms: ts,
        shop_id: Uuid::nil(),
        machine_id: None,
        power_w: w,
        voltage_v: Some(230.0),
        current_a: Some(w / 230.0),
        relay_on: Some(true),
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn minute_ms_is_a_minute() {
    assert_eq!(MINUTE_MS, 60_000);
    assert_eq!(M % MINUTE_MS, 0);
}

#[test]
fn avg_min_max_and_samples() {
    let rs: Vec<Reading> = [10.0, 30.0, 20.0, 40.0]
        .iter()
        .enumerate()
        .map(|(i, w)| r(M + i as i64 * 1000, *w))
        .collect();
    let s = MinuteSummary::summarise(M, None, &rs, None).unwrap();
    assert_eq!(s.minute_ms, M);
    assert_eq!(s.samples, 4);
    assert!(close(s.power_avg_w, 25.0));
    assert_eq!(s.power_min_w, 10.0);
    assert_eq!(s.power_max_w, 40.0);
    assert!(close(s.voltage_avg_v.unwrap(), 230.0));
    assert!(close(s.current_avg_a.unwrap(), 25.0 / 230.0));
    assert_eq!(s.relay_off_any, Some(false));
}

#[test]
fn energy_is_trapezoidal_inside_the_minute() {
    // 0 W to 3600 W over 2 s, linear: area = 3600 W·s = 1 Wh.
    let rs = [r(M, 0.0), r(M + 1000, 1800.0), r(M + 2000, 3600.0)];
    let s = MinuteSummary::summarise(M, None, &rs, None).unwrap();
    assert!(close(s.energy_wh, 1.0), "{}", s.energy_wh);
}

#[test]
fn energy_across_the_minute_edges_is_split_at_the_boundary() {
    // A steady 3600 W sampled each second from M-1 s to M+60 s: exactly 60 Wh in the minute.
    let all: Vec<Reading> = (-1..=60).map(|i| r(M + i * 1000, 3600.0)).collect();
    let prev = &all[0];
    let inside = &all[1..61];
    let next = &all[61];
    assert_eq!(inside.first().unwrap().ts_ms, M);
    assert_eq!(next.ts_ms, M + MINUTE_MS);
    let s = MinuteSummary::summarise(M, Some(prev), inside, Some(next)).unwrap();
    assert!(close(s.energy_wh, 60.0), "{}", s.energy_wh);

    // Samples off the boundary: the segment that crosses it is cut by linear interpolation.
    let prev = r(M - 500, 0.0);
    let first = r(M + 500, 7200.0);
    let s = MinuteSummary::summarise(M, Some(&prev), &[first], None).unwrap();
    // On [M, M+500]: power rises from 3600 to 7200 W → 0.5 s × 5400 W = 2700 W·s = 0.75 Wh.
    assert!(close(s.energy_wh, 0.75), "{}", s.energy_wh);
}

#[test]
fn consecutive_minutes_add_up_to_the_whole_series() {
    let series: Vec<Reading> = (0..180)
        .map(|i| r(M + i * 1000 + 300, ((i * 37) % 2000) as f64))
        .collect();
    let mut whole = 0.0;
    for w in series.windows(2) {
        whole +=
            (w[0].power_w + w[1].power_w) / 2.0 * (w[1].ts_ms - w[0].ts_ms) as f64 / 3_600_000.0;
    }
    let mut sum = 0.0;
    for k in 0..3 {
        let start = M + k * MINUTE_MS;
        let inside: Vec<Reading> = series
            .iter()
            .filter(|x| x.ts_ms >= start && x.ts_ms < start + MINUTE_MS)
            .cloned()
            .collect();
        let prev = series.iter().rev().find(|x| x.ts_ms < start);
        let next = series.iter().find(|x| x.ts_ms >= start + MINUTE_MS);
        sum += MinuteSummary::summarise(start, prev, &inside, next)
            .unwrap()
            .energy_wh;
    }
    assert!((sum - whole).abs() < 1e-6, "{sum} vs {whole}");
}

#[test]
fn gaps_longer_than_the_threshold_are_not_integrated() {
    // 10 s apart is still metered; 11 s is a gap, so no energy is invented across it.
    let rs = [r(M, 3600.0), r(M + MAX_SEGMENT_MS, 3600.0)];
    let s = MinuteSummary::summarise(M, None, &rs, None).unwrap();
    assert!(close(s.energy_wh, 10.0), "{}", s.energy_wh);
    let rs = [r(M, 3600.0), r(M + MAX_SEGMENT_MS + 1000, 3600.0)];
    let s = MinuteSummary::summarise(M, None, &rs, None).unwrap();
    assert_eq!(s.energy_wh, 0.0);
    let prev = r(M - 30_000, 3600.0);
    let s = MinuteSummary::summarise(M, Some(&prev), &[r(M + 1000, 3600.0)], None).unwrap();
    assert_eq!(s.energy_wh, 0.0);
}

#[test]
fn relay_off_any() {
    let mut off = r(M + 1000, 0.0);
    off.relay_on = Some(false);
    let s = MinuteSummary::summarise(M, None, &[r(M, 5.0), off], None).unwrap();
    assert_eq!(s.relay_off_any, Some(true));
}

#[test]
fn missing_voltage_and_current() {
    let bare = |ts, w| Reading {
        voltage_v: None,
        current_a: None,
        ..r(ts, w)
    };
    let s = MinuteSummary::summarise(M, None, &[bare(M, 1.0), bare(M + 1000, 3.0)], None).unwrap();
    assert_eq!(s.voltage_avg_v, None);
    assert_eq!(s.current_avg_a, None);
    // Averages cover only the readings that have the value.
    let s = MinuteSummary::summarise(
        M,
        None,
        &[bare(M, 1.0), r(M + 1000, 460.0), bare(M + 2000, 3.0)],
        None,
    )
    .unwrap();
    assert!(close(s.voltage_avg_v.unwrap(), 230.0));
    assert!(close(s.current_avg_a.unwrap(), 2.0));
    assert_eq!(s.samples, 3);
}

#[test]
fn empty_or_foreign_readings_give_no_summary() {
    assert!(MinuteSummary::summarise(M, None, &[], None).is_none());
    assert!(MinuteSummary::summarise(M, None, &[r(M + MINUTE_MS, 1.0)], None).is_none());
    assert!(MinuteSummary::summarise(M, None, &[r(M - 1, 1.0)], None).is_none());
}

#[test]
fn minute_of() {
    assert_eq!(MinuteSummary::minute_of(M + 59_999), M);
    assert_eq!(MinuteSummary::minute_of(M), M);
    assert_eq!(MinuteSummary::minute_of(M - 1), M - MINUTE_MS);
}
