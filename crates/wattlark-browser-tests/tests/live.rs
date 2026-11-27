//! 005 User Story 2 in a real browser: live values, gaps, disconnects and stale values (T028).

use std::time::Duration;

use wattlark_browser_tests::{PLUG_IP, Seeded, Server, browser, js, seed, wait_for};
use wattlark_drivers::DriverError;
use wattlark_drivers::fake::Behaviour;

/// Gap threshold of the test shop, in seconds (the smallest allowed, to keep tests short).
const THRESHOLD_S: u64 = 5;

fn cell(s: &Seeded, part: &str) -> String {
    format!(
        r#"document.querySelector('tr[data-device="{}"] {part}')"#,
        s.device
    )
}

/// Opens the status page and waits for the plug's first reading on it.
async fn open_status(server: &Server, page: &chromiumoxide::Page, s: &Seeded) {
    // The poller needs a moment for its first reading.
    let row = cell(s, ".power");
    for _ in 0..50 {
        page.goto(server.at(&format!("/shops/{}/status", s.shop)))
            .await
            .expect("open status");
        if js(page, &format!("{row} !== null && {row}.textContent !== ''")).await == true {
            return;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    panic!("no reading on the status page");
}

fn plug(server: &Server) -> wattlark_drivers::fake::FakePlug {
    server.lan.plug_at(PLUG_IP).expect("plug")
}

#[tokio::test(flavor = "multi_thread")]
async fn as2_1_values_update_within_2s_without_reload() {
    let Some(chrome) = browser("as2_1_values_update_within_2s_without_reload").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, THRESHOLD_S as u32).await;
    open_status(&server, &page, &s).await;
    js(&page, "window.__same_page = 1").await;
    assert_eq!(
        js(&page, &format!("{}.textContent", cell(&s, ".power"))).await,
        "2.0 W"
    );

    plug(&server).set(|p| {
        p.power_w = 1234.5;
        p.voltage_v = Some(229.4);
        p.current_a = Some(5.38);
    });
    let took = wait_for(
        &page,
        &format!("{}.textContent === '1234.5 W'", cell(&s, ".power")),
        Duration::from_secs(2),
    )
    .await;
    assert!(took.is_some(), "power did not update within 2 s");
    assert_eq!(
        js(&page, &format!("{}.textContent", cell(&s, ".voltage"))).await,
        "229.4 V"
    );
    assert_eq!(
        js(&page, &format!("{}.textContent", cell(&s, ".current"))).await,
        "5.38 A"
    );
    // Ages tick in place too.
    let age = js(&page, &format!("{}.textContent", cell(&s, ".age"))).await;
    assert!(age.as_str().unwrap().ends_with("s ago"), "{age}");
    assert_eq!(
        js(&page, "window.__same_page").await,
        1,
        "the page reloaded"
    );

    chrome.close().await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn as2_2_gap_appears_within_threshold_plus_3s() {
    let Some(chrome) = browser("as2_2_gap_appears_within_threshold_plus_3s").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, THRESHOLD_S as u32).await;
    open_status(&server, &page, &s).await;
    js(&page, "window.__same_page = 1").await;

    plug(&server).set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("gone".into())));
    let row = format!(
        r#"document.querySelector('tr[data-device="{}"]')"#,
        s.device
    );
    let took = wait_for(
        &page,
        &format!("{row}.dataset.state === 'gap'"),
        Duration::from_secs(THRESHOLD_S + 3),
    )
    .await;
    assert!(took.is_some(), "no gap on screen within threshold + 3 s");
    assert_eq!(
        js(&page, &format!("{}.textContent", cell(&s, ".state .badge"))).await,
        "Not recording"
    );
    // The cause in words, and when it started.
    assert_eq!(
        js(&page, &format!("{}.textContent", cell(&s, ".state .cause"))).await,
        "Plug not answering on the network"
    );
    assert!(
        js(&page, &format!("{} !== null", cell(&s, ".state a.scan-ip"))).await == true,
        "no scan hint for an unreachable plug"
    );
    let since = js(&page, &format!("{}.textContent", cell(&s, ".state .since"))).await;
    assert!(since.as_str().unwrap().starts_with("since 20"), "{since}");
    assert_eq!(
        js(&page, "window.__same_page").await,
        1,
        "the page reloaded"
    );

    chrome.close().await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn as2_3_disconnect_banner_then_reconnect_refreshes() {
    let Some(chrome) = browser("as2_3_disconnect_banner_then_reconnect_refreshes").await else {
        return;
    };
    let mut server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, THRESHOLD_S as u32).await;
    open_status(&server, &page, &s).await;
    js(&page, "window.__same_page = 1").await;
    let banner = "document.getElementById('conn')";
    assert_eq!(js(&page, &format!("{banner}.hidden")).await, true);

    server.cut().await;
    let shown = wait_for(&page, &format!("!{banner}.hidden"), Duration::from_secs(5)).await;
    assert!(shown.is_some(), "no disconnected banner");
    let text = js(&page, &format!("{banner}.textContent")).await;
    assert!(text.as_str().unwrap().contains("Disconnected"), "{text}");

    plug(&server).set(|p| p.power_w = 777.0);
    server.resume().await;
    let back = wait_for(
        &page,
        &format!(
            "{banner}.hidden && {}.textContent === '777.0 W'",
            cell(&s, ".power")
        ),
        Duration::from_secs(15),
    )
    .await;
    assert!(back.is_some(), "did not reconnect and show current values");
    assert_eq!(
        js(&page, "window.__same_page").await,
        1,
        "the page reloaded"
    );

    chrome.close().await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn stale_values_marked() {
    let Some(chrome) = browser("stale_values_marked").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, THRESHOLD_S as u32).await;
    open_status(&server, &page, &s).await;
    let row = format!(
        r#"document.querySelector('tr[data-device="{}"]')"#,
        s.device
    );
    assert_eq!(
        js(&page, &format!("{row}.classList.contains('stale')")).await,
        false
    );

    // No new readings: once the last one is older than the threshold it is marked, not shown as live.
    plug(&server).set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("gone".into())));
    let marked = wait_for(
        &page,
        &format!("{row}.classList.contains('stale')"),
        Duration::from_secs(THRESHOLD_S + 3),
    )
    .await;
    assert!(marked.is_some(), "old values not marked stale");
    let age = js(
        &page,
        &format!("getComputedStyle({}, '::after').content", cell(&s, ".age")),
    )
    .await;
    assert!(age.as_str().unwrap().contains("not live"), "{age}");

    chrome.close().await;
    server.stop().await;
}
