//! 009 in a real browser: a machine's one status changes on an open status page without a
//! reload.

mod browser_common;

use std::time::Duration;

use app::models::{Cycle, CycleClosing, Machine, Witness};
use browser_common::*;
use laravel::testing::prelude::*;

/// 009 AS1-6, SC-003: a cycle opening turns the card from Idle to Running without a reload.
#[laravel::test(app = browser_common::create)]
async fn f009_as1_6_a_cycle_opening_turns_the_card_running_within_2s(app: Application) {
    let Some(chrome) = chrome("f009_as1_6_a_cycle_opening_turns_the_card_running_within_2s").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    let badge = format!("{}.querySelector('[data-status]')?.textContent", card(&f));
    tab.must(format!("{badge} === 'Idle'"), "not idle").await;

    // What the recorder does when its detector opens a cycle: store it, then tell the screens.
    let started = t.now();
    Cycle::open(witness(&f).await, started).await.unwrap();
    t.recorder.live().cycle(f.device, f.machine, started).await;

    let running = format!("{badge} === 'Running'");
    let took = tab.wait_for(&running, Duration::from_secs(2)).await;
    assert!(
        took.is_some(),
        "not running within 2 s: {}",
        text(&tab, &f).await
    );
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

/// 009 SC-003 with AS3-1: a cycle closing turns the card Finished without a reload.
#[laravel::test(app = browser_common::create)]
async fn f009_sc003_a_cycle_closing_turns_the_card_finished_within_2s(app: Application) {
    let test = "f009_sc003_a_cycle_closing_turns_the_card_finished_within_2s";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let started = t.now() - 40 * 60_000;
    Cycle::open(witness(&f).await, started).await.unwrap();
    t.recorder.live().cycle(f.device, f.machine, started).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    let badge = format!("{}.querySelector('[data-status]')?.textContent", card(&f));
    tab.must(format!("{badge} === 'Running'"), "not running")
        .await;

    let closing = CycleClosing {
        ended_ms: t.now(),
        reason: None,
        energy_wh: 300.0,
        peak_w: 2000.0,
    };
    Cycle::close(f.machine, started, closing).await.unwrap();
    t.recorder.live().cycle(f.device, f.machine, started).await;

    let finished = format!("{badge} === 'Finished'");
    let took = tab.wait_for(&finished, Duration::from_secs(2)).await;
    assert!(
        took.is_some(),
        "not finished within 2 s: {}",
        text(&tab, &f).await
    );
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

/// The machine's cycle witness, as the recorder builds it.
async fn witness(f: &Fixture) -> Witness {
    let machine = Machine::find(f.machine).await.unwrap().unwrap();
    Witness {
        shop_id: f.shop,
        machine_id: f.machine,
        device_id: f.device,
        profile_id: machine.profile_id,
        profile_validated: true,
    }
}

/// 009 SC-004: a plug that stops answering shows Offline within the gap threshold plus 3 s.
#[laravel::test(app = browser_common::create)]
async fn f009_sc004_a_plug_that_stops_answering_is_offline_within_threshold_plus_3s(
    app: Application,
) {
    let test = "f009_sc004_a_plug_that_stops_answering_is_offline_within_threshold_plus_3s";
    unplugged_shows_the_gap(app, test).await;
}
