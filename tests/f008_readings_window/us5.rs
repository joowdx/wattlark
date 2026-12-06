//! US5: a window ending at now follows now; one ending before now stays put.
use super::*;

#[laravel::test]
async fn f008_us5_as1_a_last_window_ends_at_now_and_moves_with_the_clock(app: Application) {
    let f = fixture(&app).await;
    let page = f.open(&app, "?last=1800").await;
    page.equals("window.live", true)
        .equals("window.to_ms", f.now)
        .equals("window.from_ms", f.now - HOUR / 2);

    f.clock.advance(60_000);
    f.record(f.now + 30_000, f.now + 31_000, 1000, 640.0).await;
    let page = f.open(&app, "?last=1800").await;
    page.equals("window.live", true)
        .equals("window.to_ms", f.now + 60_000)
        .equals("window.from_ms", f.now + 60_000 - HOUR / 2)
        .equals("latest.0.ts_ms", f.now + 30_000)
        .equals("totals.count", 1);
}

#[laravel::test]
async fn f008_us5_as2_a_window_before_now_stays_put_as_readings_arrive(app: Application) {
    let f = fixture(&app).await;
    let query = "?from=2026-12-05T08:00&to=2026-12-05T09:00";
    f.record(
        local("2026-12-05T08:10"),
        local("2026-12-05T08:20"),
        60_000,
        300.0,
    )
    .await;
    let before = f.open(&app, query).await;

    f.clock.advance(5 * 60_000);
    f.record(f.now, f.now + 5 * 60_000, 1000, 640.0).await;
    let after = f.open(&app, query).await;
    for p in [
        "window.from_ms",
        "window.to_ms",
        "series",
        "totals",
        "latest",
        "cycles_in_window",
    ] {
        assert_eq!(prop(&before, p), prop(&after, p), "{p} moved");
    }
    after.equals("window.live", false);
}

#[laravel::test]
async fn f008_us5_as3_a_last_address_reloads_live_and_a_bad_length_is_refused(app: Application) {
    let f = fixture(&app).await;
    let page = f.open(&app, "?last=600").await;
    page.equals("window.live", true)
        .equals("window.to_ms", f.now)
        .equals("window.from_ms", f.now - 600_000)
        .equals("links.now", f.path("").as_str());

    for last in ["59", "43201", "90.5", "an%20hour", "-60"] {
        f.refused(
            &app,
            &format!("?last={last}"),
            "last",
            "Choose 1 minute to 12 hours.",
        )
        .await;
    }
}
