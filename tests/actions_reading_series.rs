//! 008 R3 and R7: the chart's points (M4), the gaps the server saw, and the window's totals.
use app::actions::reading_series::{self, Span};
use app::models::Reading;
use laravel::str::Uuid;

const HOUR: i64 = 3_600_000;

fn at(ts_ms: i64, power_w: f64) -> Reading {
    Reading {
        device_id: Uuid::nil(),
        ts_ms,
        shop_id: Uuid::nil(),
        machine_id: Some(Uuid::nil()),
        power_w,
        voltage_v: None,
        current_a: None,
        relay_on: true,
    }
}

fn every_second(from: i64, to: i64, power: impl Fn(i64) -> f64) -> Vec<Reading> {
    (from..to).step_by(1000).map(|t| at(t, power(t))).collect()
}

fn span(from_ms: i64, to_ms: i64) -> Span {
    Span { from_ms, to_ms }
}

#[test]
fn buckets_are_a_two_thousandth_of_the_padded_span_in_whole_seconds() {
    assert_eq!(reading_series::bucket_ms(span(0, 2 * 60_000)), 1000);
    assert_eq!(reading_series::bucket_ms(span(0, 18 * HOUR)), 33_000);
    assert_eq!(reading_series::bucket_ms(span(0, 2_000_001)), 2000);
}

#[test]
fn m4_keeps_each_buckets_first_lowest_highest_and_last_in_time_order() {
    let padded = span(0, 4000 * 1000);
    let bucket = reading_series::bucket_ms(padded);
    assert_eq!(bucket, 2000);
    let readings = vec![
        at(0, 5.0),
        at(500, 1.0),
        at(1000, 9.0),
        at(1500, 4.0),
        at(1900, 6.0),
    ];
    let (series, _) = reading_series::build(&readings, padded, padded, 10_000);
    assert_eq!(
        series.points,
        [(0, 5.0), (500, 1.0), (1000, 9.0), (1900, 6.0)]
    );
    assert_eq!(series.bucket_ms, 2000);
    assert_eq!((series.from_ms, series.to_ms), (0, 4_000_000));
}

#[test]
fn a_one_second_bucket_keeps_every_reading() {
    let padded = span(0, 120_000);
    let readings = every_second(0, 120_000, |t| (t % 7000) as f64);
    let (series, _) = reading_series::build(&readings, padded, padded, 10_000);
    assert_eq!(series.points.len(), readings.len());
}

#[test]
fn reading_series_sc004_every_peak_of_twelve_hours_is_kept() {
    let window = span(6 * HOUR, 18 * HOUR);
    let padded = span(0, 24 * HOUR);
    let mut seed: u64 = 8;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed >> 33
    };
    let mut spikes = Vec::new();
    let mut readings = Vec::new();
    for t in (0..24 * HOUR).step_by(1000) {
        let spike = next() % 300 == 0;
        let watts = if spike {
            500.0 + (next() % 1500) as f64
        } else {
            2.0
        };
        if spike {
            spikes.push((t, watts));
        }
        readings.push(at(t, watts));
    }
    let (series, _) = reading_series::build(&readings, window, padded, 10_000);
    assert!(
        series.points.len() <= 8000,
        "{} points",
        series.points.len()
    );
    let bucket = series.bucket_ms;
    for chunk in readings.chunk_by(|a, b| a.ts_ms / bucket == b.ts_ms / bucket) {
        let b = chunk[0].ts_ms / bucket;
        let kept: Vec<f64> = series
            .points
            .iter()
            .filter(|p| p.0 / bucket == b)
            .map(|p| p.1)
            .collect();
        let max = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::MIN, f64::max);
        assert_eq!(
            max(&mut kept.iter().copied()),
            max(&mut chunk.iter().map(|r| r.power_w))
        );
    }
    let tallest_per_bucket = spikes.iter().filter(|(t, w)| {
        spikes
            .iter()
            .all(|(u, v)| u / bucket != t / bucket || v <= w)
    });
    for spike in tallest_per_bucket {
        assert!(series.points.contains(spike), "spike {spike:?} lost");
    }
}

#[test]
fn gaps_are_the_neighbours_further_apart_than_the_threshold() {
    let padded = span(0, 100_000);
    let readings = vec![
        at(0, 1.0),
        at(10_000, 1.0),
        at(20_001, 1.0),
        at(21_000, 1.0),
    ];
    let (series, _) = reading_series::build(&readings, padded, padded, 10_000);
    assert_eq!(series.gaps, [(10_000, 20_001)]);
}

#[test]
fn energy_is_the_windows_alone_and_skips_silences() {
    let window = span(HOUR, 2 * HOUR);
    let padded = span(HOUR / 2, 5 * HOUR / 2);
    let steady = every_second(padded.from_ms, padded.to_ms, |_| 100.0);
    let (_, totals) = reading_series::build(&steady, window, padded, 10_000);
    assert!(
        (totals.energy_wh - 100.0).abs() < 1e-9,
        "{}",
        totals.energy_wh
    );
    assert_eq!(totals.count, 3600);
    assert_eq!(totals.peak_w, Some(100.0));

    let padding_only: Vec<Reading> = steady.iter().filter(|r| r.ts_ms < HOUR).cloned().collect();
    let (_, totals) = reading_series::build(&padding_only, window, padded, 10_000);
    assert_eq!(
        (totals.energy_wh, totals.count, totals.peak_w),
        (0.0, 0, None)
    );

    let silence = vec![at(HOUR, 100.0), at(HOUR + 10_001, 100.0)];
    let (_, totals) = reading_series::build(&silence, window, padded, 10_000);
    assert_eq!(totals.energy_wh, 0.0);
    let joined = vec![at(HOUR, 100.0), at(HOUR + 10_000, 100.0)];
    let (_, totals) = reading_series::build(&joined, window, padded, 10_000);
    assert!((totals.energy_wh - 100.0 * 10.0 / 3600.0).abs() < 1e-9);
}
