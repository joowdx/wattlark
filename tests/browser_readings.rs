//! 008 in a real browser: zooming and panning the readings window with a wheel, a trackpad and
//! fingers, and what the address and the page's scroll do meanwhile.

use crate::browser_common;

use std::time::Duration;

use app::services::DriverError;
use app::support::fake::Behaviour;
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
    tab.bring_to_centre(CHART).await;
    tab.js("window.__same_page = 1").await;
    tab
}

/// How far the page is scrolled: `main` scrolls inside the frame (011).
const SCROLLED: &str = "document.querySelector('main').scrollTop";

async fn scroll_y(tab: &Tab) -> f64 {
    tab.js(SCROLLED).await.as_f64().unwrap()
}

#[laravel::test(app = browser_common::create)]
async fn f008_as3_1_wheel_up_narrows_the_window_and_the_address_holds_it(app: Application) {
    let Some(chrome) = chrome("f008_as3_1").await else {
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
async fn f008_as3_5_the_page_does_not_scroll_under_a_wheel_over_the_chart(app: Application) {
    let Some(chrome) = chrome("f008_as3_5").await else {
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

    let above = tab
        .js(format!("{CHART}.getBoundingClientRect().top - 12"))
        .await;
    let off = (at.0, above.as_f64().unwrap());
    tab.wheel(off, 0.0, 120.0, 0).await;
    let scrolled = format!("{SCROLLED} !== {y}");
    tab.must(scrolled, "the page did not scroll off the chart")
        .await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f008_as3_6_a_pinch_zooms_and_one_finger_scrolls_the_page(app: Application) {
    let Some(chrome) = chrome("f008_as3_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, PHONE).await;
    tab.touch_screen().await;
    tab.bring_to_centre(CHART).await;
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
    let scrolled = format!("{SCROLLED} > {top}");
    tab.must(scrolled, "one finger did not scroll the page")
        .await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f008_as4_1_a_sideways_wheel_moves_the_window_earlier(app: Application) {
    let Some(chrome) = chrome("f008_as4_1").await else {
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
        tab.js("window.scrollX + document.querySelector('main').scrollLeft")
            .await,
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
async fn f008_as5_3_a_live_window_zoomed_at_now_stays_live(app: Application) {
    let Some(chrome) = chrome("f008_as5_3").await else {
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

/// Times, in the page, each wheel step over the chart to the chart's next change.
const TIME_REDRAWS: &str = "(() => {
  const chart = document.querySelector('[data-chart]');
  window.__redraws = [];
  let at = null;
  chart.addEventListener('wheel', () => { at = performance.now(); }, { capture: true });
  new MutationObserver(() => {
    if (at !== null) { window.__redraws.push(performance.now() - at); at = null; }
  }).observe(chart, { subtree: true, attributes: true, childList: true, characterData: true });
})()";

/// Twelve hours of a reading a second before now on the fixture's meter.
async fn twelve_hours(t: &Api, f: &Fixture) {
    use app::services::Clock;
    let now = t.clock.wall_ms() - 2000;
    exec(&format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 43200)
         INSERT OR IGNORE INTO readings (channel_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
         SELECT '{}', {now} - i * 1000, '{}', '{}', abs((i % 1200) - 600) * 3.0, 230.0, 1.0, 1 FROM n",
        channel(f.device).await,
        f.shop,
        f.machine
    ))
    .await;
}

#[laravel::test(app = browser_common::create)]
async fn f008_sc002_each_wheel_step_redraws_within_100_ms(app: Application) {
    let Some(chrome) = chrome("f008_sc002").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    twelve_hours(&t, &f).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    for size in [DESKTOP, PHONE] {
        let tab = chrome.tab(&server, size).await;
        tab.sign_in(&format!("{}?last=43200", readings(&f))).await;
        tab.must(format!("{CHART} !== null"), "no chart").await;
        tab.bring_to_centre(CHART).await;
        let count = tab.js(COUNT).await.as_f64().unwrap();
        assert!(count >= 43_000.0, "only {count} readings in the window");
        tab.js(TIME_REDRAWS).await;

        let at = tab.centre(CHART).await;
        for dy in [-120.0, -120.0, 120.0, -120.0, 120.0, 120.0] {
            tab.wheel(at, 0.0, dy, 0).await;
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        let redraws = tab.js("window.__redraws").await;
        let redraws: Vec<f64> = redraws
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_f64())
            .collect();
        assert!(redraws.len() >= 6, "{size:?}: only {redraws:?}");
        assert!(
            redraws.iter().all(|ms| *ms < 100.0),
            "{size:?}: {redraws:?}"
        );
    }
    chrome.close().await;
}

/// Where the parts of a machine's page stand: the picture, the name, the window's form and the chart.
const PLACES: &str =
    "['header[data-part=header] svg', 'h1', 'form[aria-label=Window]', '[data-chart]']
    .map(part => {
        const el = document.querySelector(part);
        return el.getBoundingClientRect().top + el.closest('main').scrollTop;
    })";

/// The places at each width. Up to 820 px only the picture and the name count: they stand above the
/// words, which take the lines they need there.
async fn places(tab: &Tab) -> Vec<Vec<f64>> {
    let mut at = Vec::new();
    for ((width, height), parts) in [(PHONE, 2), (TABLET, 2), ((821, 1024), 4), (DESKTOP, 4)] {
        tab.resize(width, height).await;
        let mut tops: Vec<f64> = serde_json::from_value(tab.js(PLACES).await).unwrap();
        tops.truncate(parts);
        at.push(tops);
    }
    at
}

/// FR-032: nothing on a machine's page moves when its meter stops answering in the middle of a cycle
/// with an order in it, nor from there to a machine with no meter.
#[laravel::test(app = browser_common::create)]
async fn f019_fr032_a_machines_page_stays_in_place(app: Application) {
    let Some(chrome) = chrome("f019_fr032").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let bare = t.create_machine(f.shop, "Washer 9").await;
    an_order_with_steps(f.shop, f.machine).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_readings(&chrome, &server, &f, DESKTOP).await;
    let shows =
        |code: &str| format!("document.querySelector('header [data-status={code}]') !== null");

    start_run(&t, f.run(), t.now()).await;
    tab.must(shows("running"), "it does not run").await;
    let running = places(&tab).await;

    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));
    let gone = tab.wait_for(shows("offline"), GAP_WITHIN).await;
    assert!(gone.is_some(), "it is not offline");
    let words = tab
        .js("document.querySelector('header[data-part=header]').textContent")
        .await;
    for part in ["Order", "A cycle was running", "look for it on the network"] {
        assert!(words.as_str().unwrap().contains(part), "no {part}: {words}");
    }
    assert_eq!(places(&tab).await, running, "it moved when it went offline");

    tab.open(&format!("/shops/{}/machines/{bare}/readings", f.shop))
        .await;
    assert_eq!(places(&tab).await, running, "no meter stands elsewhere");
    chrome.close().await;
}
