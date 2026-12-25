//! 005 User Story 2 in a real browser: live values, gaps, a cut connection and old values. The
//! manual clock moves with real time while the page is open, so the recorder polls as served.

mod browser_common;
mod f014_common;

use std::time::{Duration, Instant};

use browser_common::*;
use chromiumoxide::cdp::browser_protocol::emulation::SetCpuThrottlingRateParams;
use f014_common::floor;
use laravel::testing::prelude::*;

#[laravel::test(app = browser_common::create)]
async fn f005_as2_1_values_update_within_2s_without_reload(app: Application) {
    let Some(chrome) = chrome("f005_as2_1_values_update_within_2s_without_reload").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    assert!(
        text(&tab, &f).await.contains("2 W"),
        "{}",
        text(&tab, &f).await
    );

    f.meter.set(|p| {
        p.power_w = 1234.5;
        p.voltage_v = Some(229.4);
        p.current_a = Some(5.38);
    });
    let shown = format!("{}.textContent.includes('1,235 W')", card(&f));
    let took = tab.wait_for(&shown, Duration::from_millis(2500)).await;
    let now = text(&tab, &f).await;
    assert!(took.is_some(), "power did not update within 2 s: {now}");
    assert!(now.contains("229.4 V") && now.contains("5.38 A"), "{now}");
    assert_eq!(
        tab.js(format!("/\\d+\\.\\d s ago/.test({}.textContent)", card(&f)))
            .await,
        true
    );
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as2_2_gap_appears_within_threshold_plus_3s(app: Application) {
    unplugged_shows_the_gap(app, "f005_as2_2_gap_appears_within_threshold_plus_3s").await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_sc003_unplugged_plug_shows_offline_with_its_cause(app: Application) {
    let test = "f005_sc003_unplugged_plug_shows_offline_with_its_cause";
    unplugged_shows_the_gap(app, test).await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as2_3_disconnect_banner_then_reconnect_shows_current_values(app: Application) {
    let test = "f005_as2_3_disconnect_banner_then_reconnect_shows_current_values";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let mut server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    let banner = "document.querySelector('[role=status][aria-live]')";
    assert_eq!(tab.js(format!("{banner}.textContent")).await, "");

    server.cut();
    let cut = format!("{banner}.textContent.includes('Disconnected')");
    tab.must(&cut, "no disconnected banner").await;

    f.meter.set(|p| p.power_w = 777.0);
    server.resume().await;
    let back = format!(
        "{banner}.textContent === '' && {}.textContent.includes('777 W')",
        card(&f)
    );
    let took = tab.wait_for(&back, Duration::from_secs(15)).await;
    assert!(
        took.is_some(),
        "did not reconnect and show current values: {}",
        text(&tab, &f).await
    );
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as2_3_stale_values_are_not_shown_as_live(app: Application) {
    let Some(chrome) = chrome("f005_as2_3_stale_values_are_not_shown_as_live").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;

    // The recorder's clock stops, so no new reading arrives: once the last one is older than
    // the threshold it is no longer shown as live.
    drop(clock);
    let stale = format!("{}.textContent.includes('No reading')", card(&f));
    let took = tab.wait_for(&stale, GAP_WITHIN).await;
    let now = text(&tab, &f).await;
    assert!(took.is_some(), "an old reading still shown as live: {now}");
    assert!(!now.contains(" s ago"), "{now}");
    chrome.close().await;
}

/// SC-004: each of several changes reaches the screen within 2 s of the meter reading it.
#[laravel::test(app = browser_common::create)]
async fn f005_sc004_live_values_never_more_than_2s_behind(app: Application) {
    let Some(chrome) = chrome("f005_sc004_live_values_never_more_than_2s_behind").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;

    for (watts, shown) in [(1111.0, "1,111 W"), (555.0, "555 W"), (2048.0, "2,048 W")] {
        f.meter.set(|p| p.power_w = watts);
        let cond = format!("{}.textContent.includes({shown:?})", card(&f));
        let took = tab.wait_for(&cond, Duration::from_secs(3)).await;
        let now = text(&tab, &f).await;
        let took = took.unwrap_or_else(|| panic!("{shown} not on screen: {now}"));
        assert!(took < Duration::from_secs(2), "{shown} took {took:?}");
    }
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

/// Seconds from navigating to the status page of a 20-machine shop until every card shows a
/// reading, with the CPU slowed 4×; `None` without Chrome.
async fn status_page_of_20_machines(app: &Application, test: &str) -> Option<Duration> {
    let chrome = chrome(test).await?;
    let t = Api::with_owner(app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let macs: Vec<String> = (1..=20)
        .map(|i| format!("AA:BB:CC:DD:EF:{i:02X}"))
        .collect();
    for (i, mac) in macs.iter().enumerate() {
        t.add_meter(&format!("192.168.1.{}", 101 + i), mac);
    }
    t.scan(shop, account).await.assert_ok();
    for (i, mac) in macs.iter().enumerate() {
        let machine = t.create_machine(shop, &format!("Washer {}", i + 1)).await;
        t.register(shop, account, mac, Some(machine))
            .await
            .assert_status(201);
    }
    let _clock = pump(&t.clock);
    let server = serve(app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    tab.page
        .execute(SetCpuThrottlingRateParams::new(4.0))
        .await
        .expect("CPU throttle");

    let ready = "document.querySelectorAll('article[id^=meter-][data-state=recording]').length === 20
        && [...document.querySelectorAll('article[id^=meter-]')].every(a => /\\d W/.test(a.textContent))";
    let start = Instant::now();
    tab.page
        .goto(format!("{}/shops/{shop}/status", server.url))
        .await
        .expect("open status");
    tab.must(ready, "not every machine shows a reading").await;
    let took = start.elapsed();
    chrome.close().await;
    Some(took)
}

#[laravel::test(app = browser_common::create)]
async fn f005_sc008_status_20_machines_shows_data_under_2s(app: Application) {
    let test = "f005_sc008_status_20_machines_shows_data_under_2s";
    if let Some(took) = status_page_of_20_machines(&app, test).await {
        assert!(took < Duration::from_secs(2), "took {took:?}");
    }
}

#[laravel::test(app = browser_common::create)]
async fn f006_us2_as3_status_page_20_machines_under_2s(app: Application) {
    let test = "f006_us2_as3_status_page_20_machines_under_2s";
    if let Some(took) = status_page_of_20_machines(&app, test).await {
        assert!(took < Duration::from_secs(2), "took {took:?}");
    }
}

#[laravel::test(app = browser_common::create)]
async fn f006_sc004_status_page_20_machines_opens_under_2s(app: Application) {
    let test = "f006_sc004_status_page_20_machines_opens_under_2s";
    if let Some(took) = status_page_of_20_machines(&app, test).await {
        assert!(took < Duration::from_secs(2), "took {took:?}");
    }
}

/// 014 SC-006: each step of an order from To wash to Ready is in a second window within 5 s,
/// without a reload.
#[laravel::test(app = browser_common::create)]
async fn f014_sc006_each_step_shows_in_a_second_window_within_5s(app: Application) {
    let Some(chrome) = chrome("f014_sc006").await else {
        return;
    };
    let f = floor(&app).await;
    let _clock = pump(&f.clock);
    let order = f.sell(1, 1, Some("Mrs. Reyes")).await;
    let server = serve(&app).await;
    let queue = f.p.path("/queue");
    let marking = chrome.tab(&server, PHONE).await;
    marking.sign_in_as_factory_owner(&queue).await;
    let watching = chrome.window(&server, DESKTOP).await;
    watching.open(&queue).await;
    watching.js("window.__same_page = 1").await;
    let row = format!("[data-order=\"{}\"]", order.number);
    let in_stage = |stage: &str| format!("{} !== null", q(&format!("[data-stage={stage}] {row}")));
    watching.must(in_stage("to_wash"), "not to wash").await;

    let sheet = "[role=dialog]";
    for (step, machine, stage) in [
        ("Put in a washer", Some("Washer 2"), "washing"),
        ("Put in a dryer", Some("Dryer 1"), "drying"),
        ("Packed", None, "ready"),
    ] {
        marking.click(&q(&row)).await;
        marking.still().await;
        marking.click(&button(sheet, step)).await;
        if let Some(machine) = machine {
            let choice = q(&format!("{sheet} [data-machine=\"{machine}\"]"));
            marking.click(&choice).await;
        }
        let took = watching
            .wait_for(in_stage(stage), Duration::from_secs(5))
            .await;
        assert!(took.is_some(), "{stage} was not shown within 5 s");
        marking.must(in_stage(stage), "the step is not shown").await;
        marking.form_closed().await;
    }
    assert_eq!(watching.js("window.__same_page").await, 1, "it reloaded");
    assert_eq!(watching.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}
