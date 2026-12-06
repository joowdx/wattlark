//! US2: stepping the window by its length, by a day, and back to now.
use super::*;

const YESTERDAY: &str = "?from=2026-12-04T16:00&to=2026-12-04T19:00";

#[laravel::test]
async fn f008_us2_as1_back_moves_earlier_by_the_window_length(app: Application) {
    let f = fixture(&app).await;
    let page = f.open(&app, YESTERDAY).await;
    let back = f.path("?from=2026-12-04T13:00:00&to=2026-12-04T16:00:00");
    page.equals("links.back", back.as_str());

    let page = f.open(&app, &back[back.find('?').unwrap()..]).await;
    page.equals("window.from_ms", local("2026-12-04T13:00"))
        .equals("window.to_ms", local("2026-12-04T16:00"))
        .equals("window.live", false);
}

#[laravel::test]
async fn f008_us2_as2_a_day_back_and_forward_keep_the_times_of_day(app: Application) {
    let f = fixture(&app).await;
    let page = f
        .open(&app, "?from=2026-12-03T16:00&to=2026-12-03T19:00")
        .await;
    let day_back = f.path("?from=2026-12-02T16:00:00&to=2026-12-02T19:00:00");
    let day_forward = f.path("?from=2026-12-04T16:00:00&to=2026-12-04T19:00:00");
    page.equals("links.day_back", day_back.as_str())
        .equals("links.day_forward", day_forward.as_str())
        .equals(
            "links.forward",
            f.path("?from=2026-12-03T19:00:00&to=2026-12-03T22:00:00")
                .as_str(),
        );
}

#[laravel::test]
async fn f008_us2_as3_no_step_forward_from_now_and_a_step_past_now_stops_at_now(app: Application) {
    let f = fixture(&app).await;
    let page = f.open(&app, "").await;
    page.equals("window.live", true)
        .equals("links.forward", Value::Null)
        .equals("links.day_forward", Value::Null);

    let page = f
        .open(&app, "?from=2026-12-05T08:00&to=2026-12-05T09:30")
        .await;
    page.equals("links.forward", f.path("?last=5400").as_str());
    let page = f.open(&app, YESTERDAY).await;
    page.equals("links.day_forward", f.path("?last=10800").as_str());
}

#[laravel::test]
async fn f008_us2_as4_now_is_the_default_window(app: Application) {
    let f = fixture(&app).await;
    let page = f.open(&app, YESTERDAY).await;
    page.equals("links.now", f.path("").as_str());

    let page = f.open(&app, "").await;
    page.equals("window.live", true)
        .equals("window.to_ms", f.now)
        .equals("window.from_ms", f.now - HOUR);
}
