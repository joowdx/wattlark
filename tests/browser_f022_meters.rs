//! 022 User Story 1 in a real browser: Meters lists meters and nothing else, and each says what it
//! signs in with.

use crate::browser_common;

use app::support::fake::{FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD};
use browser_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// Shop "Main" with "Washer 1" to "Washer 6", each on its own meter, all on one account.
async fn six_washers(t: &Api) -> (Uuid, Vec<(Uuid, Uuid)>) {
    let shop = t.create_shop("Main").await;
    let washers = washers(t, shop, 6).await;
    (shop, washers)
}

/// The independent test of the story, with AS1-1, AS1-3 and AS1-4: no account is listed, a meter
/// tells its own, and all six use the password that is typed at one of them.
#[laravel::test(app = browser_common::create)]
async fn f022_as1_4_one_new_password_is_for_every_meter_of_the_account(app: Application) {
    let Some(chrome) = chrome("f022_as1_4").await else {
        return;
    };
    let axe = axe_source();
    let t = Api::with_owner(&app).await;
    let (shop, washers) = six_washers(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.must(
        "document.querySelectorAll('main li').length === 6
            && document.querySelectorAll('main li[data-meter]').length === 6",
        "the page lists something else than the six meters",
    )
    .await;
    tab.does_not_hold(&q("main"), TAPO_USERNAME).await;
    tab.does_not_hold(&q("main"), "ccount").await;
    tab.holds(&q("main"), &["6 meters"]).await;

    let (_, meter) = washers[0];
    tab.open_form(&meter_row(meter), "Simulated P110M").await;
    let signs_in = format!("{TAPO_USERNAME} · Simulated");
    tab.holds(
        &q(OVERLAY),
        &[
            "Washer 1",
            &signs_in,
            "Password set on",
            "5 other meters use it",
        ],
    )
    .await;

    for scheme in ["light", "dark"] {
        tab.prefers(scheme).await;
        let what = format!("a meter's details, {scheme}");
        tab.fits(&what, PHONE.0).await;
        tab.axe_clean(&what, &axe).await;
        assert_eq!(tab.small_targets().await, json!([]), "{what}");
    }

    for i in 1..=6 {
        let fake = t.lan.meter_at(&format!("192.168.1.{}", 100 + i)).unwrap();
        fake.set(|m| m.password = CHANGED_PASSWORD.into());
    }
    tab.click(&button(OVERLAY, "New password")).await;
    tab.titled(&format!("New password for {TAPO_USERNAME}"))
        .await;
    tab.focused(&q("#meter-password"), "the password").await;
    tab.holds(
        &q(OVERLAY),
        &["This account opens 6 meters: ", "Washer 1", "Washer 6"],
    )
    .await;
    tab.type_keys(CHANGED_PASSWORD).await;
    tab.enter().await;
    tab.titled("Simulated P110M").await;
    tab.holds(&q("body"), &["Password saved."]).await;
    tab.done().await;

    // No meter answers to the old password any more.
    let _clock = pump(&t.clock);
    let read = "SELECT count(DISTINCT channel_id) FROM readings";
    assert_eq!(eventually(read, 6).await, 6, "not every meter signs in");
    chrome.close().await;
}

/// AS1-1 and AS1-2: the line under the title counts meters, also when there are none.
#[laravel::test(app = browser_common::create)]
async fn f022_as1_2_the_page_counts_meters_alone(app: Application) {
    let Some(chrome) = chrome("f022_as1_2").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.save_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let meters = format!("/shops/{shop}/meters");
    tab.sign_in(&meters).await;
    tab.holds(&q("main"), &["No meters yet."]).await;
    tab.does_not_hold(&q("main"), TAPO_USERNAME).await;

    t.meter_in(shop, account, (METER_IP, METER_MAC), None).await;
    tab.open(&meters).await;
    tab.holds(&q("main"), &["1 meter", "No machine", "Simulated P110M"])
        .await;
    tab.does_not_hold(&q("main"), "ccount").await;
    chrome.close().await;
}

/// AS1-5: what a meter with its own password says, and one that needs nothing.
#[laravel::test(app = browser_common::create)]
async fn f022_as1_5_a_meter_without_an_account_says_so(app: Application) {
    let Some(chrome) = chrome("f022_as1_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let (own, fake) = t
        .model_in(shop, FAKE_OWN_PASSWORD, (METER_IP, METER_MAC), &[])
        .await;
    let (open, _) = t
        .model_in(
            shop,
            FAKE_NO_SIGN_IN,
            ("192.168.1.51", "AA:BB:CC:DD:EE:02"),
            &[],
        )
        .await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.open_form(&meter_row(open), "Simulated Plug 0").await;
    tab.holds(&q(OVERLAY), &["No sign-in needed"]).await;
    let asks = format!("({}) != null", button(OVERLAY, "New password"));
    assert_eq!(tab.js(asks).await, false, "asks for a password");
    tab.done().await;

    tab.open_form(&meter_row(own), "Simulated Wired 1").await;
    tab.holds(&q(OVERLAY), &["Password set on"]).await;
    fake.set(|m| m.password = CHANGED_PASSWORD.into());
    tab.click(&button(OVERLAY, "New password")).await;
    tab.titled("New password for Simulated Wired 1").await;
    tab.holds(&q(OVERLAY), &["It is for this meter only."])
        .await;
    tab.type_keys("not-its-password").await;
    tab.enter().await;
    tab.must(
        "document.querySelector('#meter-password-error') !== null",
        "a wrong password was taken",
    )
    .await;
    tab.fill("#meter-password", CHANGED_PASSWORD).await;
    tab.enter().await;
    tab.titled("Simulated Wired 1").await;
    chrome.close().await;
}

/// The page by keyboard alone: open a meter, take its machine off, stop reading it, and leave.
#[laravel::test(app = browser_common::create)]
async fn f022_us1_a_meter_by_keyboard_alone(app: Application) {
    let Some(chrome) = chrome("f022_us1_keyboard").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;

    let row = meter_row(f.device);
    tab.tab_to(&row).await;
    tab.enter().await;
    tab.titled("Simulated P110M").await;
    tab.tab_to(&button(OVERLAY, "Disable")).await;
    tab.enter().await;
    tab.asks("Stop reading this meter?").await;
    tab.holds(
        &q(QUESTION),
        &["Washer 1 will not be counted until you enable it again."],
    )
    .await;
    tab.tab_to(&button(QUESTION, "Disable")).await;
    tab.enter().await;
    let disabled = "SELECT count(*) FROM meters WHERE NOT enabled";
    assert_eq!(eventually(disabled, 1).await, 1, "still read");
    let enable = button(OVERLAY, "Enable");
    tab.must(format!("({enable}) != null"), "no way back").await;
    tab.tab_to(&enable).await;
    tab.enter().await;
    assert_eq!(eventually(disabled, 0).await, 0, "not read again");
    let disable = button(OVERLAY, "Disable");
    tab.must(format!("({disable}) != null"), "still disabled")
        .await;
    tab.escape().await;
    tab.form_closed().await;
    tab.focused(&row, "the meter's row").await;
    chrome.close().await;
}

/// AS2-7, and 019 AS2-6: the warning about a refused password opens the field for it, once.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_7_the_warning_opens_the_password_of_the_account(app: Application) {
    let Some(chrome) = chrome("f022_as2_7").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    the_password_is_refused(&t, &f.meter).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/events", f.shop)).await;

    let warning = q(&format!("a[href$=\"#password-{}\"]", f.device));
    tab.click(&warning).await;
    tab.titled(&format!("New password for {TAPO_USERNAME}"))
        .await;
    tab.focused(&q("#meter-password"), "the password").await;
    tab.must(
        "location.pathname.endsWith('/meters') && location.hash === ''",
        "the address would open it again",
    )
    .await;
    chrome.close().await;
}

/// AS2-7 for a password of the meter's own: Status leads to the same field.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_7_status_opens_the_password_of_the_meter(app: Application) {
    let Some(chrome) = chrome("f022_as2_7_own").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let washer = t.create_machine(shop, "Washer 1").await;
    let (meter, fake) = t
        .model_in(shop, FAKE_OWN_PASSWORD, (METER_IP, METER_MAC), &[washer])
        .await;
    the_password_is_refused(&t, &fake).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/status")).await;

    let way = q(&format!("main a[href$=\"#password-{meter}\"]"));
    tab.must(format!("{way} !== null"), "no way to the password")
        .await;
    tab.click(&way).await;
    tab.titled("New password for Simulated Wired 1").await;
    tab.focused(&q("#meter-password"), "the password").await;
    tab.type_keys(CHANGED_PASSWORD).await;
    tab.enter().await;
    tab.titled("Simulated Wired 1").await;
    tab.holds(&q(&channel_part(channel_at(meter, 1).await)), &["Washer 1"])
        .await;
    chrome.close().await;
}
