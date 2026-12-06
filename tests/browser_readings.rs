//! 008 in a real browser: zooming and panning the readings window with a wheel, a trackpad and
//! fingers, and what the address and the page's scroll do meanwhile.

mod browser_common;

use std::time::Duration;

use browser_common::*;
use laravel::testing::prelude::*;

const CHART: &str = "document.querySelector('[data-chart]')";
/// Longer than the 250 ms pause after which the page asks for the settled window.
const SETTLE: Duration = Duration::from_millis(600);

fn readings(f: &Fixture) -> String {
    format!("/shops/{}/machines/{}/readings", f.shop, f.machine)
}

/// The shown window's length in ms, from the chart.
async fn length(tab: &Tab) -> f64 {
    let len = tab
        .js(format!("{CHART}.dataset.toMs - {CHART}.dataset.fromMs"))
        .await;
    len.as_f64().unwrap()
}

/// Opens the readings page signed in at `size`, with the chart centred in the window.
async fn open_readings(chrome: &Chrome, server: &Server, f: &Fixture, size: (i64, i64)) -> Tab {
    let tab = chrome.tab(server, size).await;
    tab.sign_in(&readings(f)).await;
    tab.must(format!("{CHART} !== null"), "no chart").await;
    tab.js(format!("{CHART}.scrollIntoView({{ block: 'center' }})"))
        .await;
    tab.js("window.__same_page = 1").await;
    tab
}

async fn scroll_y(tab: &Tab) -> f64 {
    tab.js("window.scrollY").await.as_f64().unwrap()
}

#[laravel::test(app = browser_common::create)]
async fn f008_us3_as1_wheel_up_narrows_the_window_and_the_address_holds_it(app: Application) {
    let Some(chrome) = chrome("f008_us3_as1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, DESKTOP).await;
    let before = length(&tab).await;

    let at = tab.centre(CHART).await;
    tab.wheel(at, 0.0, -300.0, 0).await;
    let narrower = format!("{CHART}.dataset.toMs - {CHART}.dataset.fromMs < {before}");
    tab.must(narrower, "the window did not narrow").await;
    tab.must(
        "new URLSearchParams(location.search).has('from')",
        "the address does not hold the window",
    )
    .await;
    tokio::time::sleep(SETTLE).await;

    let after = length(&tab).await;
    assert!(after < before, "{after} not under {before}");
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    let search = tab.js("location.search").await;
    assert!(
        search.as_str().unwrap().contains("to="),
        "no to in {search}"
    );
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f008_us3_as5_the_page_does_not_scroll_under_a_wheel_over_the_chart(app: Application) {
    let Some(chrome) = chrome("f008_us3_as5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, (DESKTOP.0, 500)).await;
    let y = scroll_y(&tab).await;

    let at = tab.centre(CHART).await;
    for _ in 0..3 {
        tab.wheel(at, 0.0, 120.0, 0).await;
    }
    tokio::time::sleep(SETTLE).await;
    assert_eq!(scroll_y(&tab).await, y, "the page scrolled under the chart");

    let off = (
        at.0,
        at.1 - tab
            .js(format!("{CHART}.getBoundingClientRect().height"))
            .await
            .as_f64()
            .unwrap(),
    );
    tab.wheel(off, 0.0, 120.0, 0).await;
    let scrolled = format!("window.scrollY !== {y}");
    tab.must(scrolled, "the page did not scroll off the chart")
        .await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f008_us3_as6_a_pinch_zooms_and_one_finger_scrolls_the_page(app: Application) {
    let Some(chrome) = chrome("f008_us3_as6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, PHONE).await;
    tab.touch_screen().await;
    tab.js(format!("{CHART}.scrollIntoView({{ block: 'center' }})"))
        .await;
    let before = length(&tab).await;

    let (x, y) = tab.centre(CHART).await;
    tab.drag_fingers(
        &[(x - 30.0, y), (x + 30.0, y)],
        &[(x - 120.0, y), (x + 120.0, y)],
        10,
    )
    .await;
    let narrower = format!("{CHART}.dataset.toMs - {CHART}.dataset.fromMs < {before}");
    tab.must(narrower, "the pinch did not zoom").await;

    tokio::time::sleep(SETTLE).await;
    let top = scroll_y(&tab).await;
    tab.drag_fingers(&[(x, y + 60.0)], &[(x, y - 140.0)], 10)
        .await;
    let scrolled = format!("window.scrollY > {top}");
    tab.must(scrolled, "one finger did not scroll the page")
        .await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f008_us4_as1_a_sideways_wheel_moves_the_window_earlier(app: Application) {
    let Some(chrome) = chrome("f008_us4_as1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, DESKTOP).await;
    let before = length(&tab).await;
    let to = tab
        .js(format!("+{CHART}.dataset.toMs"))
        .await
        .as_f64()
        .unwrap();

    let at = tab.centre(CHART).await;
    tab.wheel(at, -200.0, 0.0, 0).await;
    let earlier = format!("+{CHART}.dataset.toMs < {to} - 60000");
    tab.must(earlier, "the window did not move earlier").await;
    tokio::time::sleep(SETTLE).await;

    assert!(
        (length(&tab).await - before).abs() < 1.0,
        "the length changed"
    );
    assert_eq!(
        tab.js("window.scrollX").await,
        0,
        "the page scrolled sideways"
    );
    tab.must(
        "new URLSearchParams(location.search).has('from')",
        "the address does not hold the window",
    )
    .await;
    chrome.close().await;
}

/// The chart heading's reading count.
const COUNT: &str = "+document.querySelector('[aria-labelledby=chart-heading]').textContent.match(/([\\d,]+) readings/)[1].replace(/,/g, '')";
const NEWEST: &str = "document.querySelector('table tbody tr')?.textContent";

#[laravel::test(app = browser_common::create)]
async fn f008_us5_as3_a_live_window_zoomed_at_now_stays_live(app: Application) {
    let Some(chrome) = chrome("f008_us5_as3").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, DESKTOP).await;
    let before = length(&tab).await;

    let at = tab.centre(CHART).await;
    tab.wheel(at, 0.0, 300.0, 0).await;
    let wider = format!("{CHART}.dataset.toMs - {CHART}.dataset.fromMs > {before}");
    tab.must(wider, "the window did not widen").await;
    tab.must(
        "new URLSearchParams(location.search).has('last') && !location.search.includes('from')",
        "the address is not on last=",
    )
    .await;

    let newest = tab.js(NEWEST).await;
    let count = tab.js(COUNT).await.as_f64().unwrap();
    tab.must(
        format!("{NEWEST} !== {newest}"),
        "no new reading streamed in",
    )
    .await;
    let counted = format!("{COUNT} > {count}");
    let polled = tab.wait_for(&counted, Duration::from_secs(8)).await;
    assert!(polled.is_some(), "the window's totals were not refreshed");
    chrome.close().await;
}
