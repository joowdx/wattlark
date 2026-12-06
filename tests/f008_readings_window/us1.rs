//! US1: choosing a past window by from and to, and FR-003's refusals.
use super::*;

const YESTERDAY: &str = "?from=2026-12-04T16:00&to=2026-12-04T19:00";

#[laravel::test]
async fn f008_us1_as1_from_and_to_set_the_chart_cycles_energy_and_list(app: Application) {
    let f = fixture(&app).await;
    let (from, to) = (local("2026-12-04T16:00"), local("2026-12-04T19:00"));
    f.record(from - 2 * HOUR, to + 2 * HOUR, 10_000, 100.0)
        .await;
    let inside = f.cycle(from + HOUR, from + 2 * HOUR).await;
    f.cycle(from - 5 * HOUR, from - 4 * HOUR).await;

    let page = f.open(&app, YESTERDAY).await;
    page.equals("window.from_ms", from)
        .equals("window.to_ms", to)
        .equals("window.live", false)
        .equals("totals.count", 1080)
        .equals("totals.peak_w", 100.0)
        .equals("series.from_ms", from - 3 * HOUR / 2)
        .equals("series.to_ms", to + 3 * HOUR / 2)
        .equals("latest.0.ts_ms", to - 10_000)
        .has_count("latest", 20)
        .has_count("cycles_in_window", 1)
        .equals("cycles_in_window.0.started_ms", inside.started_ms);
    let energy = prop(&page, "totals.energy_wh").as_f64().unwrap();
    assert!((energy - 300.0).abs() < 1e-6, "{energy}");
}

#[laravel::test]
async fn f008_us1_as2_an_end_not_after_the_start_or_over_12_hours_is_refused(app: Application) {
    let f = fixture(&app).await;
    let backwards = "?from=2026-12-04T19:00&to=2026-12-04T16:00";
    f.refused(&app, backwards, "to", "End after the start.")
        .await;
    let same = "?from=2026-12-04T19:00&to=2026-12-04T19:00";
    f.refused(&app, same, "to", "End after the start.").await;
    let long = "?from=2026-12-04T06:00&to=2026-12-04T18:00:01";
    f.refused(&app, long, "to", "Choose 12 hours or less.")
        .await;
}

#[laravel::test]
async fn f008_us1_as3_a_window_without_readings_shows_none(app: Application) {
    let f = fixture(&app).await;
    let page = f.open(&app, YESTERDAY).await;
    page.has_count("series.points", 0)
        .has_count("series.gaps", 0)
        .has_count("latest", 0)
        .equals("totals.count", 0)
        .equals("totals.energy_wh", 0.0)
        .equals("totals.peak_w", Value::Null);
}

#[laravel::test]
async fn f008_us1_as4_the_address_brings_the_same_window_back(app: Application) {
    let f = fixture(&app).await;
    f.record(
        local("2026-12-04T15:00"),
        local("2026-12-04T20:00"),
        60_000,
        5.0,
    )
    .await;
    let first = f.open(&app, YESTERDAY).await;
    let again = f.open(&app, YESTERDAY).await;
    for path in ["window", "series", "totals", "latest", "links"] {
        assert_eq!(prop(&first, path), prop(&again, path), "{path}");
    }
}

#[laravel::test]
async fn f008_us1_as5_cycles_crossing_the_edges_keep_their_real_times(app: Application) {
    let f = fixture(&app).await;
    let (from, to) = (local("2026-12-04T16:00"), local("2026-12-04T19:00"));
    let early = f.cycle(from - 2 * HOUR, from + HOUR).await;
    let late = f.cycle(to - HOUR, to + 2 * HOUR).await;

    let page = f.open(&app, YESTERDAY).await;
    page.has_count("cycles_in_window", 2);
    let started: Vec<i64> = (0..2)
        .map(|i| ms(&page, &format!("cycles_in_window.{i}.started_ms")))
        .collect();
    assert!(started.contains(&early.started_ms) && started.contains(&late.started_ms));
    let ended: Vec<i64> = (0..2)
        .map(|i| ms(&page, &format!("cycles_in_window.{i}.ended_ms")))
        .collect();
    assert!(ended.contains(&(from + HOUR)) && ended.contains(&(to + 2 * HOUR)));
}

#[laravel::test]
async fn f008_us1_as6_a_gap_in_the_window_breaks_the_line(app: Application) {
    let f = fixture(&app).await;
    let from = local("2026-12-04T16:00");
    f.record(from, from + HOUR, 1000, 3.0).await;
    f.record(from + HOUR + 300_000, from + 3 * HOUR, 5000, 3.0)
        .await;

    let page = f.open(&app, YESTERDAY).await;
    page.has_count("series.gaps", 1)
        .equals("series.gaps.0", [from + HOUR - 1000, from + HOUR + 300_000]);
}

#[laravel::test]
async fn f008_fr003_text_that_is_not_a_date_and_time_is_refused(app: Application) {
    let f = fixture(&app).await;
    let query = "?from=2026-12-04&to=2026-12-04T19:00";
    f.refused(&app, query, "from", "Enter a date and time.")
        .await;
    let query = "?from=2026-12-04T16:00&to=tomorrow";
    f.refused(&app, query, "to", "Enter a date and time.").await;
}

#[laravel::test]
async fn f008_fr003_a_window_under_a_minute_is_refused(app: Application) {
    let f = fixture(&app).await;
    let query = "?from=2026-12-04T16:00&to=2026-12-04T16:00:59";
    f.refused(&app, query, "to", "Choose at least 1 minute.")
        .await;
    let page = f
        .open(&app, "?from=2026-12-04T16:00&to=2026-12-04T16:01")
        .await;
    page.equals("window.to_ms", local("2026-12-04T16:01"));
}

#[laravel::test]
async fn f008_fr003_an_end_after_now_is_refused_unless_within_a_minute(app: Application) {
    let f = fixture(&app).await;
    let query = "?from=2026-12-05T09:00&to=2026-12-05T10:01:01";
    f.refused(&app, query, "to", "End at now or earlier.").await;
    let page = f
        .open(&app, "?from=2026-12-05T09:30&to=2026-12-05T10:01")
        .await;
    page.equals("window.live", true)
        .equals("window.to_ms", f.now)
        .equals("window.from_ms", f.now - 31 * 60_000);
}

#[laravel::test]
async fn f008_fr003_a_start_without_an_end_is_refused(app: Application) {
    let f = fixture(&app).await;
    f.refused(
        &app,
        "?from=2026-12-04T16:00",
        "from",
        "Enter both a start and an end.",
    )
    .await;
    f.refused(
        &app,
        "?to=2026-12-04T16:00",
        "from",
        "Enter both a start and an end.",
    )
    .await;
}

#[laravel::test]
async fn f008_fr003_from_to_with_last_is_refused(app: Application) {
    let f = fixture(&app).await;
    let query = format!("{YESTERDAY}&last=600");
    f.refused(
        &app,
        &query,
        "last",
        "Choose from and to, or a length, not both.",
    )
    .await;
}
