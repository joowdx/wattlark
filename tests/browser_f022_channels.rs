//! 022 User Story 4 in a real browser: one meter for several machines.

use crate::browser_common;

use app::services::DriverError;
use app::support::fake::{Behaviour, FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS, MeterState};
use browser_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const CLAMPS: &str = "Simulated Clamp 3";
const PAIR: &str = "Simulated Wired 2";
const WHICH: &str = "Which machine is on which channel?";

/// Shop "Main" with "Washer 1" and "Washer 2" on the first two channels of a meter.
struct Clamps {
    shop: Uuid,
    meter: Uuid,
    washers: [Uuid; 2],
}

async fn clamps(t: &Api) -> Clamps {
    let shop = t.create_shop("Main").await;
    let body = json!({ "gap_threshold_s": THRESHOLD_S });
    t.patch(&format!("/api/shops/{shop}"), body)
        .await
        .assert_ok();
    let washers = [
        t.create_machine(shop, "Washer 1").await,
        t.create_machine(shop, "Washer 2").await,
    ];
    let (meter, _) = t
        .model_in(shop, FAKE_THREE_CHANNELS, (METER_IP, METER_MAC), &washers)
        .await;
    Clamps {
        shop,
        meter,
        washers,
    }
}

/// Counts whether `machine` is on channel `number` of `meter` now.
async fn on_channel(meter: Uuid, number: i64, machine: Uuid) -> String {
    format!(
        "SELECT count(*) FROM machine_channels WHERE to_ms IS NULL
         AND channel_id = '{}' AND machine_id = '{machine}'",
        channel_at(meter, number).await
    )
}

/// AS4-1: after adding, each channel has its power now, and gets a machine or stays free.
#[laravel::test(app = browser_common::create)]
async fn f022_as4_1_each_channel_gets_a_machine_or_stays_free(app: Application) {
    let Some(chrome) = chrome("f022_as4_1").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let washer = t.create_machine(shop, "Washer 1").await;
    let dryer = t.create_machine(shop, "Dryer 2").await;
    let fake = t.lan.add(
        METER_IP,
        MeterState::of(FAKE_THREE_CHANNELS, METER_MAC, OWN_PASSWORD),
    );
    fake.set(|m| {
        for (channel, power_w) in m.channels.iter_mut().zip([310.0, 4.0, 1200.0]) {
            channel.power_w = power_w;
        }
    });
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.look_for_meters("1 meter found, 1 to add.").await;
    tab.choose_found(METER_MAC, CLAMPS).await;
    let machine = tab.js("document.querySelector('#meter-machine') === null");
    assert_eq!(machine.await, true, "asks for one machine");
    tab.fill("#meter-password", OWN_PASSWORD).await;
    tab.save_new_meter().await;
    tab.titled(WHICH).await;

    let meter: Uuid = tab
        .js("document.querySelector('main li[data-meter]').id.slice('meter-'.length)")
        .await
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let select = async |number| format!("channel-{}", channel_at(meter, number).await);
    for part in ["Channel 1", "Channel 2", "Channel 3", "310", "4", "1,200"] {
        tab.holds(&q(OVERLAY), &[part]).await;
    }
    for number in 1..=3 {
        tab.holds(&q(&format!("[id='{}']", select(number).await)), &["Free"])
            .await;
    }
    tab.fits(WHICH, PHONE.0).await;
    tab.axe_clean(WHICH, &axe).await;
    assert_eq!(tab.small_targets().await, json!([]));

    tab.choose(&select(1).await, "Dryer 2").await;
    tab.choose(&select(3).await, "Washer 1").await;
    tab.click(&button(OVERLAY, "Done")).await;
    tab.titled(ADD_METER).await;
    tab.holds(&q(&found(METER_MAC)), &["Added", "Washer 1", "Dryer 2"])
        .await;
    for (number, machine) in [(1, dryer), (3, washer)] {
        let there = on_channel(meter, number, machine).await;
        assert_eq!(eventually(&there, 1).await, 1, "channel {number}");
    }
    tab.done().await;
    tab.holds(&meter_row(meter), &["Washer 1", "Dryer 2", CLAMPS])
        .await;
    chrome.close().await;
}

/// AS4-3: a machine gets another channel of its meter, and the one it was on is free.
#[laravel::test(app = browser_common::create)]
async fn f022_as4_3_a_machine_gets_another_channel(app: Application) {
    let Some(chrome) = chrome("f022_as4_3").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let c = clamps(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/meters", c.shop)).await;

    tab.open_form(&meter_row(c.meter), CLAMPS).await;
    let first = channel_at(c.meter, 1).await;
    let second = channel_at(c.meter, 2).await;
    let third = channel_at(c.meter, 3).await;
    tab.holds(&q(&channel_part(first)), &["Channel 1", "Washer 1"])
        .await;
    tab.holds(&q(&channel_part(second)), &["Channel 2", "Washer 2"])
        .await;
    tab.holds(&q(&channel_part(third)), &["Channel 3", "Free"])
        .await;

    tab.tab_to(&button(OVERLAY, "Change Channel 3")).await;
    tab.enter().await;
    tab.choose(&format!("channel-{third}"), "Washer 1").await;
    tab.click(&button(&channel_part(third), "Save")).await;
    tab.asks("Move Washer 1 to Channel 3?").await;
    tab.answer("Move the machine").await;
    let moved = on_channel(c.meter, 3, c.washers[0]).await;
    assert_eq!(eventually(&moved, 1).await, 1, "not on Channel 3");
    tab.holds(&q(&channel_part(third)), &["Washer 1"]).await;
    tab.holds(&q(&channel_part(first)), &["Free"]).await;
    tab.holds(&q(&channel_part(second)), &["Washer 2"]).await;
    chrome.close().await;
}

/// AS4-4: a meter that does not answer is one row on Status that names its machines.
#[laravel::test(app = browser_common::create)]
async fn f022_as4_4_a_silent_meter_is_one_row_for_all_its_machines(app: Application) {
    let Some(chrome) = chrome("f022_as4_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let c = clamps(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let read = "SELECT count(DISTINCT channel_id) FROM readings";
    assert!(eventually(read, 3).await >= 2, "the meter is not read");
    tab.sign_in(&format!("/shops/{}/status", c.shop)).await;
    let fake = t.lan.meter_at(METER_IP).unwrap();
    fake.set(|m| m.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));

    let rows = "document.querySelectorAll('[aria-labelledby=look-heading] > ul > li')";
    let shown = tab.wait_for(format!("{rows}.length > 0"), GAP_WITHIN).await;
    assert!(shown.is_some(), "the machines are not on Status");
    tab.must(
        format!(
            "{rows}.length === 1 && ['Washer 1', 'Washer 2'].every(n => {rows}[0].textContent.includes(n))"
        ),
        "not one row for both",
    )
    .await;
    let ways = tab.js(format!(
        "[...{rows}[0].querySelectorAll('a, button')].filter(e => e.textContent === 'Find meter').length"
    ));
    assert_eq!(ways.await, 1, "not one way out");
    chrome.close().await;
}

/// AS4-5: nothing says "channel" of a meter that has one.
#[laravel::test(app = browser_common::create)]
async fn f022_as4_5_one_channel_is_never_mentioned(app: Application) {
    let Some(chrome) = chrome("f022_as4_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    t.create_machine(f.shop, "Dryer 2").await;
    t.meter_in(
        f.shop,
        f.account,
        ("192.168.1.51", "AA:BB:CC:DD:EE:02"),
        None,
    )
    .await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;
    let mentioned = "/channel/i.test(document.body.innerText)";

    tab.open_form(&meter_row(f.device), "Simulated P110M").await;
    tab.click(&button(OVERLAY, "Change")).await;
    assert_eq!(tab.js(mentioned).await, false, "in the details");
    for page in ["meters", "machines", "status"] {
        tab.open(&format!("/shops/{}/{page}", f.shop)).await;
        tab.holds(&q("main"), &["Simulated P110M"]).await;
        assert_eq!(tab.js(mentioned).await, false, "on {page}");
    }
    tab.open_form(&button("main", "Choose machine"), "Fit a meter")
        .await;
    assert_eq!(tab.js(mentioned).await, false, "in Fit a meter");
    chrome.close().await;
}

/// AS4-6: a machine without a meter is offered the free channels alone, with their power now.
#[laravel::test(app = browser_common::create)]
async fn f022_as4_6_the_free_channels_are_offered(app: Application) {
    let Some(chrome) = chrome("f022_as4_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let c = clamps(&t).await;
    let dryer = t.create_machine(c.shop, "Dryer 3").await;
    let (pair, fake) = t
        .model_in(
            c.shop,
            FAKE_TWO_CHANNELS,
            ("192.168.1.51", "AA:BB:CC:DD:EE:02"),
            &[],
        )
        .await;
    fake.set(|m| m.channels[1].power_w = 412.0);
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/status", c.shop)).await;

    let look = "[aria-labelledby=look-heading]";
    tab.open_form(&button(look, "Add a meter"), "Fit a meter")
        .await;
    tab.click(&q("#fit-meter")).await;
    let offered = "[...document.querySelectorAll('[role=option]')].map(o => o.textContent)";
    for start in [
        format!("{CLAMPS} · Channel 3 · "),
        format!("{PAIR} · Channel 1 · "),
        format!("{PAIR} · Channel 2 · 412 W"),
    ] {
        tab.must(
            format!("{offered}.some(o => o.startsWith({start:?}))"),
            &format!("{start:?} is not offered"),
        )
        .await;
    }
    let taken = tab
        .js(format!(
            "{offered}.some(o => o.startsWith('{CLAMPS} · Channel 1'))"
        ))
        .await;
    assert_eq!(taken, false, "a channel with a machine is offered");
    tab.escape().await;
    tab.choose("fit-meter", "Channel 2 · 412 W").await;
    tab.click(&button(OVERLAY, "Fit the meter")).await;
    let fitted = on_channel(pair, 2, dryer).await;
    assert_eq!(eventually(&fitted, 1).await, 1, "not on Channel 2");
    chrome.close().await;
}

/// AS4-7: before a meter is disabled, the page names every machine that is not counted then.
#[laravel::test(app = browser_common::create)]
async fn f022_as4_7_disabling_names_all_its_machines(app: Application) {
    let Some(chrome) = chrome("f022_as4_7").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let c = clamps(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/meters", c.shop)).await;

    tab.open_form(&meter_row(c.meter), CLAMPS).await;
    tab.click(&button(OVERLAY, "Disable")).await;
    tab.asks("Stop reading this meter?").await;
    tab.holds(
        &q(QUESTION),
        &["Washer 1", "Washer 2", "will not be counted"],
    )
    .await;
    let disabled = "SELECT count(*) FROM meters WHERE NOT enabled";
    assert_eq!(scalar(disabled).await, 0, "disabled before the answer");
    tab.click(&button(QUESTION, "Disable")).await;
    assert_eq!(eventually(disabled, 1).await, 1, "still read");
    chrome.close().await;
}
