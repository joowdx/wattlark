//! 022 User Story 2 in a real browser: one button adds a meter of any maker, and asks only what that
//! meter needs. The rules of 019 User Story 3 that still hold are here too.

use crate::browser_common;

use app::services::DriverError;
use app::support::fake::{
    Behaviour, FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_THREE_CHANNELS, MeterState,
};
use browser_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const P110M: &str = "Simulated P110M";
const LOOKING: &str = "Looking on the shop's network…";
const THROW_AWAY: &str = "Throw away your changes?";
const SECOND_IP: &str = "192.168.1.51";
const SECOND_MAC: &str = "AA:BB:CC:DD:EE:02";
const THIRD_IP: &str = "192.168.1.52";
const THIRD_MAC: &str = "AA:BB:CC:DD:EE:03";
/// On another subnet, where a scan of the network does not reach.
const FAR_IP: &str = "172.27.50.9";

/// Shop "Main" with "Washer 1" and "Dryer 2", a saved account, and two new meters that open with it.
async fn two_new_meters(t: &Api) -> (Uuid, String) {
    let shop = t.create_shop("Main").await;
    t.save_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.create_machine(shop, "Washer 1").await;
    t.create_machine(shop, "Dryer 2").await;
    t.add_meter(METER_IP, METER_MAC);
    t.add_meter(SECOND_IP, SECOND_MAC);
    (shop, format!("/shops/{shop}/meters"))
}

/// Whether the page itself, not the form over it, lists `n` meters.
async fn lists(tab: &Tab, n: usize) {
    tab.must(
        format!("document.querySelectorAll('main li[data-meter]').length === {n}"),
        &format!("the page does not list {n} meters"),
    )
    .await;
}

/// The mistake at the field `id`, once it says all of `words`.
async fn mistake(tab: &Tab, id: &str, words: &str) {
    tab.holds(&q(&format!("#{id}-error")), &[words]).await;
}

async fn value(tab: &Tab, field: &str) -> String {
    let value = tab
        .js(format!("document.querySelector('{field}').value"))
        .await;
    value.as_str().unwrap().to_owned()
}

/// Counts in `window.__left` each time another page is shown.
const LEAVES: &str = "(() => { window.__left = 0; const meters = location.pathname;
    document.addEventListener('inertia:navigate', () => { if (location.pathname !== meters) window.__left++; }); })()";

/// The independent test of the story, and 019 SC-002: a new shop adds a meter with an account, one
/// with its own password and one that needs neither, and never leaves the page.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_1_three_makes_of_meter_in_a_new_shop(app: Application) {
    let Some(chrome) = chrome("f022_as2_1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.create_machine(shop, "Washer 1").await;
    t.add_meter(METER_IP, METER_MAC);
    for (model, ip, mac) in [
        (FAKE_OWN_PASSWORD, SECOND_IP, SECOND_MAC),
        (FAKE_NO_SIGN_IN, THIRD_IP, THIRD_MAC),
    ] {
        t.lan.add(ip, MeterState::of(model, mac, OWN_PASSWORD));
    }
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;
    tab.js(LEAVES).await;
    tab.does_not_hold(&q("main"), "ccount").await;

    tab.look_for_meters("3 meters found, 3 to add.").await;
    tab.choose_found(METER_MAC, P110M).await;
    tab.focused(&q("#meter-login"), "the login").await;
    tab.type_keys(TAPO_USERNAME).await;
    tab.fill("#meter-password", TAPO_PASSWORD).await;
    tab.save_new_meter().await;
    tab.summary("3 meters found, 2 to add.").await;
    tab.focused(&q(&found(METER_MAC)), "the meter just added")
        .await;
    tab.holds(&q(&found(METER_MAC)), &["Added", "No machine"])
        .await;

    // AS2-4: its own password and no login.
    tab.choose_found(SECOND_MAC, "Simulated Wired 1").await;
    tab.focused(&q("#meter-password"), "the password").await;
    let login = tab.js("document.querySelector('#meter-login, #meter-account') === null");
    assert_eq!(login.await, true, "asks for a login");
    tab.type_keys(OWN_PASSWORD).await;
    tab.save_new_meter().await;
    tab.summary("3 meters found, 1 to add.").await;

    // AS2-5: nothing but the machine.
    tab.choose_found(THIRD_MAC, "Simulated Plug 0").await;
    tab.holds(&q(OVERLAY), &["No sign-in needed"]).await;
    let asked = tab.js(format!(
        "document.querySelectorAll('{OVERLAY} input:not([type=hidden], [aria-hidden=true])').length"
    ));
    assert_eq!(asked.await, 0, "asks more than the machine");
    tab.choose("meter-machine", "Washer 1").await;
    tab.save_new_meter().await;
    tab.summary("3 meters found.").await;
    tab.holds(&q(&found(THIRD_MAC)), &["Added", "Washer 1"])
        .await;
    tab.holds(&q("body"), &["Meter added to Washer 1."]).await;
    tab.done().await;
    lists(&tab, 3).await;
    tab.focused(&button("main", ADD_METER), ADD_METER).await;
    assert_eq!(tab.js("window.__left").await, 0, "left the page");
    chrome.close().await;
}

/// 019 SC-002: the same by keyboard alone.
#[laravel::test(app = browser_common::create)]
async fn f019_sc002_a_meter_is_added_by_keyboard_alone(app: Application) {
    let Some(chrome) = chrome("f019_sc002_keyboard").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.add_meter(METER_IP, METER_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;
    tab.js(LEAVES).await;

    tab.tab_to(&button("main", ADD_METER)).await;
    tab.enter().await;
    tab.titled(ADD_METER).await;
    tab.summary("1 meter found, 1 to add.").await;
    tab.tab_to(&button(&found(METER_MAC), "Add")).await;
    tab.enter().await;
    tab.titled(P110M).await;
    tab.focused(&q("#meter-login"), "the login").await;
    tab.type_keys(TAPO_USERNAME).await;
    tab.tab_to(&q("#meter-password")).await;
    tab.type_keys(TAPO_PASSWORD).await;
    tab.enter().await;
    tab.summary("1 meter found.").await;
    tab.tab_to(&button(OVERLAY, "Done")).await;
    tab.enter().await;
    tab.form_closed().await;
    lists(&tab, 1).await;
    tab.focused(&button("main", ADD_METER), ADD_METER).await;
    assert_eq!(tab.js("window.__left").await, 0, "left the page");
    chrome.close().await;
}

/// AS2-2, AS2-10 and 019 AS3-3: it looks by itself, over the page, and what it finds is in the same
/// pop-up. Closing it while it looks is allowed.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_10_it_looks_for_meters_by_itself(app: Application) {
    let Some(chrome) = chrome("f022_as2_10").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (_, meters) = two_new_meters(&t).await;
    let named = t.lan.meter_at(METER_IP).unwrap();
    named.set(|m| m.name = Some("Left wall".into()));
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&meters).await;
    let summary = q(&format!("{OVERLAY} [role=status]"));

    t.lan.hold_scans(true);
    tab.look_for_meters(LOOKING).await;
    tab.focused(&summary, "the line that says it looks").await;
    tab.holds(&q(OVERLAY), &["Finding your networks…"]).await;

    // AS2-19: nothing closes it, and the browser asks before the page goes.
    tab.escape().await;
    let stays = "!dispatchEvent(new Event('beforeunload', { cancelable: true }))";
    assert_eq!(
        tab.js(stays).await,
        true,
        "the page goes without a question"
    );
    assert!(tab.form_is_open().await, "Escape closed it");
    tab.js(format!("{}.dataset.same = 1", q(OVERLAY))).await;
    let field = tab.js("document.querySelector('#meter-address') !== null");
    assert_eq!(field.await, true, "no field for the address");
    t.lan.hold_scans(false);
    tab.summary("2 meters found, 2 to add.").await;
    assert_eq!(tab.js(stays).await, false, "it still asks to stay");
    let same = tab.js(format!("{}.dataset.same", q(OVERLAY))).await;
    assert_eq!(same, "1", "not the same pop-up");
    for (mac, ip) in [(METER_MAC, METER_IP), (SECOND_MAC, SECOND_IP)] {
        tab.holds(&q(&found(mac)), &[P110M, ip, mac]).await;
    }
    tab.holds(&q(&found(METER_MAC)), &["Left wall"]).await;
    chrome.close().await;
}

/// AS2-3, AS2-8, AS2-14 and 019 AS3-4: the saved account is chosen already, meters are added one
/// after another, and what another shop took meanwhile is refused at its own form.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_4_meters_are_added_one_after_another(app: Application) {
    let Some(chrome) = chrome("f019_as3_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (_, meters) = two_new_meters(&t).await;
    t.add_meter(THIRD_IP, THIRD_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&meters).await;

    tab.look_for_meters("3 meters found, 3 to add.").await;
    tab.choose_found(METER_MAC, P110M).await;
    tab.holds(&q("#meter-account"), &[TAPO_USERNAME]).await;
    let password = tab.js("document.querySelector('#meter-password') === null");
    assert_eq!(password.await, true, "asks for a saved password");
    tab.choose("meter-machine", "Washer 1").await;
    tab.save_new_meter().await;
    tab.summary("3 meters found, 2 to add.").await;
    tab.holds(&q(&found(METER_MAC)), &["Added", "Washer 1"])
        .await;

    let other = t.create_shop("Other").await;
    let account = t.save_account(other, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.meter_in(other, account, (SECOND_IP, SECOND_MAC), None)
        .await;
    tab.choose_found(SECOND_MAC, P110M).await;
    tab.save_new_meter().await;
    tab.holds(&q(OVERLAY), &["This meter is already in another shop."])
        .await;
    tab.click(&button(OVERLAY, "Back")).await;
    tab.titled(ADD_METER).await;

    tab.choose_found(THIRD_MAC, P110M).await;
    tab.save_new_meter().await;
    tab.holds(&q(&found(THIRD_MAC)), &["Added"]).await;
    tab.done().await;
    lists(&tab, 2).await;
    assert_eq!(count("vendor_accounts").await, 2, "one account a shop");

    tab.look_for_meters("3 meters found.").await;
    tab.holds(&q(&found(SECOND_MAC)), &["In another shop"])
        .await;
    tab.holds(&q(&found(METER_MAC)), &["Added", "Washer 1"])
        .await;
    chrome.close().await;
}

/// AS2-6 and 019 AS3-7: after a wrong password the form is as it was typed, and nothing was added.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_6_a_wrong_password_keeps_the_form(app: Application) {
    let Some(chrome) = chrome("f022_as2_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.create_machine(shop, "Dryer 2").await;
    t.add_meter(METER_IP, METER_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.look_for_meters("1 meter found, 1 to add.").await;
    tab.choose_found(METER_MAC, P110M).await;
    tab.fill("#meter-login", TAPO_USERNAME).await;
    tab.fill("#meter-password", "not-the-password").await;
    tab.choose("meter-machine", "Dryer 2").await;
    tab.save_new_meter().await;
    tab.must(
        "document.querySelector('#meter-password').getAttribute('aria-invalid') === 'true'",
        "no mistake at the password",
    )
    .await;
    assert_eq!(value(&tab, "#meter-login").await, TAPO_USERNAME);
    tab.holds(&q("#meter-machine"), &["Dryer 2"]).await;
    assert_eq!(count("meters").await, 0);
    assert_eq!(count("vendor_accounts").await, 0);

    tab.fill("#meter-password", TAPO_PASSWORD).await;
    tab.save_new_meter().await;
    tab.summary("1 meter found.").await;
    tab.holds(&q("body"), &["Meter added to Dryer 2."]).await;
    chrome.close().await;
}

/// 019 AS3-6: the refused password of a saved account is entered there, with what else it opens.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_6_a_refused_password_is_entered_there(app: Application) {
    let Some(chrome) = chrome("f019_as3_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    f.meter.set(|m| m.password = CHANGED_PASSWORD.into());
    t.add_meter(SECOND_IP, SECOND_MAC)
        .set(|m| m.password = CHANGED_PASSWORD.into());
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;

    tab.look_for_meters("2 meters found, 1 to add.").await;
    tab.choose_found(SECOND_MAC, P110M).await;
    tab.save_new_meter().await;
    mistake(&tab, "meter-password", "refused").await;
    tab.holds(&q(OVERLAY), &["It also counts for", "Washer 1"])
        .await;
    tab.holds(&q("#meter-account"), &[TAPO_USERNAME]).await;
    tab.focused(&q("#meter-password"), "the password").await;
    tab.type_keys(CHANGED_PASSWORD).await;
    tab.enter().await;
    tab.summary("2 meters found.").await;
    assert_eq!(count("vendor_accounts").await, 1);
    chrome.close().await;
}

/// AS2-11 and 019 AS3-5: a meter on another subnet is found by its address.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_5_a_meter_on_another_subnet_is_found_by_its_address(app: Application) {
    let Some(chrome) = chrome("f019_as3_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.save_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.add_meter(FAR_IP, METER_MAC);
    t.lan.beyond_broadcast(FAR_IP);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    let none = "No meters found. Check that the meter is on and on the shop's network.";
    tab.look_for_meters(none).await;
    tab.tab_to(&q("#meter-address")).await;
    tab.type_keys(FAR_IP).await;
    tab.enter().await;
    tab.focused(&q(&found(METER_MAC)), "the meter at that address")
        .await;
    tab.holds(&q(&found(METER_MAC)), &[P110M, FAR_IP]).await;
    tab.choose_found(METER_MAC, P110M).await;
    tab.save_new_meter().await;
    tab.holds(&q(&found(METER_MAC)), &["Added"]).await;
    chrome.close().await;
}

/// AS2-12 and AS2-13: what is wrong with an address is said at it, and the address stays.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_12_an_address_without_a_meter_says_what_is_there(app: Application) {
    let Some(chrome) = chrome("f022_as2_12").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (_, meters) = two_new_meters(&t).await;
    let printer = "192.168.1.200";
    t.lan.something_else(printer);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&meters).await;
    tab.look_for_meters("2 meters found, 2 to add.").await;

    let works = format!("{OVERLAY} [aria-label='Meters that work']");
    for (address, told) in [
        ("not an address", "Type an IP address".to_owned()),
        (NOWHERE, format!("Nothing answers at {NOWHERE}.")),
        (
            printer,
            format!("Something answers at {printer}, but it is not a meter this program knows."),
        ),
    ] {
        let listed = tab.js(format!("{} !== null", q(&works))).await;
        assert_eq!(listed, false, "the list is open before {address}");
        tab.fill("#meter-address", address).await;
        tab.click(&button(OVERLAY, "Find")).await;
        mistake(&tab, "meter-address", &told).await;
        assert_eq!(value(&tab, "#meter-address").await, address);
        tab.focused(&q("#meter-address"), "the address").await;
    }
    tab.holds(&q(&works), &["Simulated", "P110M", "Not tried yet"])
        .await;
    tab.holds(&q(&found(METER_MAC)), &[P110M]).await;
    chrome.close().await;
}

/// AS2-13 and AS2-15: a model that does not work yet is in the list and cannot be added, one that
/// was not tried can, and the list of those that work is a press away.
#[laravel::test(app = browser_common::create)]
async fn f022_as2_15_which_meters_work(app: Application) {
    let Some(chrome) = chrome("f022_as2_15").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    for (model, ip, mac) in [
        ("SIM-X9", METER_IP, METER_MAC),
        (FAKE_THREE_CHANNELS, SECOND_IP, SECOND_MAC),
    ] {
        t.lan.add(ip, MeterState::of(model, mac, OWN_PASSWORD));
    }
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;
    tab.look_for_meters("2 meters found, 1 to add.").await;

    tab.holds(&q(&found(METER_MAC)), &["SIM-X9", "Not supported yet"])
        .await;
    let add = format!("({}) != null", button(&found(METER_MAC), "Add"));
    assert_eq!(tab.js(add).await, false, "it can be added");
    tab.holds(&q(&found(SECOND_MAC)), &["Not tried yet"]).await;

    tab.click(&button(OVERLAY, "Which meters work?")).await;
    let works = q(&format!("{OVERLAY} [aria-label='Meters that work']"));
    tab.holds(&works, &["Simulated", "P110M", "Clamp 3", "Not tried yet"])
        .await;
    chrome.close().await;
}

/// What was chosen and not saved is not lost without a word (019 US3), nor is a machine taken from
/// its meter without asking.
#[laravel::test(app = browser_common::create)]
async fn f019_us3_a_chosen_machine_is_not_lost_without_a_word(app: Application) {
    let Some(chrome) = chrome("f019_us3_a_chosen_machine").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    t.add_meter(SECOND_IP, SECOND_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let meters = format!("/shops/{}/meters", f.shop);
    tab.sign_in(&meters).await;
    tab.look_for_meters("2 meters found, 1 to add.").await;
    tab.choose_found(SECOND_MAC, P110M).await;

    tab.choose("meter-machine", "Washer 1").await;
    tab.escape().await;
    tab.asks(THROW_AWAY).await;
    tab.answer("Keep editing").await;
    tab.titled(P110M).await;
    tab.holds(&q("#meter-machine"), &["Washer 1"]).await;

    tab.save_new_meter().await;
    tab.asks("Move Washer 1 to this meter?").await;
    assert_eq!(count("meters").await, 1, "added before the answer");
    tab.answer("Move the machine").await;
    tab.summary("2 meters found.").await;
    tab.holds(&q(&found(SECOND_MAC)), &["Added", "Washer 1"])
        .await;
    tab.open(&meters).await;
    assert!(!tab.form_is_open().await, "the list is still there");
    chrome.close().await;
}

/// 019 AS3-8: the next step of an Offline machine opens Add meter, once.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_8_the_next_step_of_an_offline_machine_looks_for_meters(app: Application) {
    let Some(chrome) = chrome("f019_as3_8").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open_status(&chrome, &server, &f).await;
    f.meter
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("unplugged".into())));
    let link = q("a[href$='/meters#add']");
    let shown = tab.wait_for(format!("{link} !== null"), GAP_WITHIN).await;
    assert!(shown.is_some(), "no next step");
    tab.js("window.__same_page = 1").await;

    tab.click(&link).await;
    tab.titled(ADD_METER).await;
    let at = "location.pathname.endsWith('/meters') && location.hash === ''";
    tab.must(at, "#add is still in the address").await;
    tab.done().await;

    let on_meters = format!("({}) != null", button("main", ADD_METER));
    tab.js("location.reload()").await;
    tab.must(
        format!("window.__same_page === undefined && {on_meters}"),
        "not loaded again",
    )
    .await;
    assert!(!tab.form_is_open().await, "opened by loading again");
    tab.js("history.back()").await;
    tab.must(
        "location.pathname.endsWith('/status')",
        "not back on Status",
    )
    .await;
    tab.js("history.forward()").await;
    tab.must(format!("{at} && {on_meters}"), "not on Meters again")
        .await;
    tab.still().await;
    assert!(!tab.form_is_open().await, "opened by going back to it");
    chrome.close().await;
}

/// 019 SC-003: a found meter takes at most three presses, and a new password three.
#[laravel::test(app = browser_common::create)]
async fn f019_sc003_a_meter_takes_few_presses(app: Application) {
    let Some(chrome) = chrome("f019_sc003").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (_, meters) = two_new_meters(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&meters).await;
    tab.js("window.__presses = 0; document.addEventListener('click', e => { if (e.isTrusted) window.__presses++; }, true)")
        .await;
    let presses = async || {
        let n = tab.js("window.__presses").await;
        tab.js("window.__presses = 0").await;
        n.as_i64().unwrap()
    };

    tab.look_for_meters("2 meters found, 2 to add.").await;
    tab.choose_found(METER_MAC, P110M).await;
    tab.save_new_meter().await;
    tab.summary("2 meters found, 1 to add.").await;
    assert!(presses().await <= 3, "a found meter");
    tab.done().await;
    presses().await;

    tab.open_form(&q("main li[data-meter] button"), P110M).await;
    tab.click(&button(OVERLAY, "New password")).await;
    tab.titled(&format!("New password for {TAPO_USERNAME}"))
        .await;
    tab.type_keys(TAPO_PASSWORD).await;
    tab.click(&button(OVERLAY, "Save the password")).await;
    tab.titled(P110M).await;
    assert!(presses().await <= 3, "a new password");
    chrome.close().await;
}

/// 019 SC-004: with a list longer than the window, no form of Meters moves the page behind it.
#[laravel::test(app = browser_common::create)]
async fn f019_sc004_nothing_on_meters_moves_behind_a_form(app: Application) {
    let Some(chrome) = chrome("f019_sc004").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = a_full_shop(&t).await;
    for i in 3..=7 {
        let (ip, mac) = (
            format!("192.168.1.{}", 60 + i),
            format!("AA:BB:CC:DD:EE:0{i}"),
        );
        t.meter_in(f.shop, f.account, (&ip, &mac), None).await;
    }
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;
    for (width, height) in [(1280, 480), (360, 560)] {
        tab.resize(width, height).await;
        for (opener, title) in [
            (button("main", ADD_METER), ADD_METER),
            (meter_row(f.device), P110M),
        ] {
            tab.bring_to_centre(&opener).await;
            let before = tab.places().await;
            tab.open_form(&opener, title).await;
            assert_eq!(tab.places().await, before, "{title} at {width}: moved");
            if title == ADD_METER {
                tab.must(
                    format!("({}) != null", button(OVERLAY, "Scan again")),
                    "still looking",
                )
                .await;
                assert_eq!(tab.places().await, before, "found at {width}: moved");
            }
            tab.done().await;
            assert_eq!(tab.places().await, before, "{title} at {width}: closing");
        }
    }
    chrome.close().await;
}
