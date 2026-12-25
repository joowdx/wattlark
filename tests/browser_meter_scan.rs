//! 019 User Stories 2 and 3 in a real browser: the accounts, the scan and adding a meter, all on the
//! Meters page.

mod browser_common;

use app::actions::accounts;
use app::models::AccountStatus;
use app::services::DriverError;
use app::support::fake::{Behaviour, FAKE_DRIVER};
use browser_common::*;
use laravel::testing::prelude::*;

const SCAN: &str = "Scan the network";
const FOUND: &str = "Meters found";
const THROW_AWAY: &str = "Throw away your changes?";
const SECOND_MAC: &str = "AA:BB:CC:DD:EE:02";
const SECOND_IP: &str = "192.168.1.51";

/// Shop "Main" with an account and the machines "Washer 1" and "Dryer 2", and two meters on the
/// network that are not registered. Gives the path of its Meters page.
async fn two_new_meters(t: &Api) -> String {
    let shop = t.create_shop("Main").await;
    t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.create_machine(shop, "Washer 1").await;
    t.create_machine(shop, "Dryer 2").await;
    t.add_meter(METER_IP, METER_MAC);
    t.add_meter(SECOND_IP, SECOND_MAC);
    format!("/shops/{shop}/meters")
}

fn row(mac: &str) -> String {
    format!("{OVERLAY} li[data-mac='{mac}']")
}

fn machine_of(mac: &str) -> String {
    format!("machine-{}", mac.replace(':', ""))
}

/// Whether the page itself, not the form over it, lists this meter.
fn on_the_page(mac: &str) -> String {
    format!(
        "[...document.querySelectorAll('main li[data-meter]')].some(e => e.textContent.includes({mac:?}))"
    )
}

async fn titled(tab: &Tab, title: &str) {
    tab.must(
        format!(
            "document.querySelector('{OVERLAY} [data-slot$=-title]')?.textContent === {title:?}"
        ),
        &format!("no form called {title}"),
    )
    .await;
    tab.still().await;
}

/// Whether the form's first line, which has the focus, ends with `words`.
async fn first_line(tab: &Tab, words: &str) {
    tab.must(
        format!(
            "(e => e?.getAttribute('role') === 'status' && e.textContent.endsWith({words:?}))
             (document.activeElement)"
        ),
        &format!("the first line does not say {words:?} with the focus on it"),
    )
    .await;
}

async fn scan(tab: &Tab) {
    tab.open_form(&button("main", SCAN), SCAN).await;
    tab.click(&button(OVERLAY, SCAN)).await;
    titled(tab, FOUND).await;
}

async fn focused(tab: &Tab, el: &str, what: &str) {
    tab.must(
        format!("document.activeElement === ({el})"),
        &format!("{what} has no focus"),
    )
    .await;
}

/// AS2-6: the warning about a refused password leads to that account's row, in view.
#[laravel::test(app = browser_common::create)]
async fn f019_as2_6_the_warning_opens_meters_at_the_account(app: Application) {
    let Some(chrome) = chrome("f019_as2_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    // No meter signs in with it, so nothing takes the refusal back.
    let refused = "refused@example.com";
    let account = t.create_account(f.shop, refused, TAPO_PASSWORD).await;
    accounts::change_status(account, AccountStatus::NeedsPassword, "auth_failed")
        .await
        .unwrap();
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{}/events", f.shop)).await;

    let row = format!("[id=\"account-{account}\"]");
    tab.click(&format!(
        "document.querySelector('a[href$=\"#account-{account}\"]')"
    ))
    .await;
    tab.must(
        format!(
            "location.pathname.endsWith('/meters') && {} !== null",
            q(&row)
        ),
        "the warning does not open Meters",
    )
    .await;
    tab.must(
        format!(
            "(() => {{ const {{ top, bottom }} = {}.getBoundingClientRect();
                return top > -1 && bottom <= innerHeight; }})()",
            q(&row)
        ),
        "the account's row is not in view",
    )
    .await;
    chrome.close().await;
}

/// AS3-2 and AS3-3: the scan is a form over the page that cannot be closed while it runs, and
/// what it found is in the same pop-up.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_3_the_scan_runs_and_ends_in_one_pop_up(app: Application) {
    let Some(chrome) = chrome("f019_as3_3").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let meters = two_new_meters(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&meters).await;

    tab.open_form(&button("main", SCAN), SCAN).await;
    focused(&tab, &q("#scan-target"), "IP address").await;
    tab.js("window.__same_page = 1").await;
    tab.js(format!("{}.dataset.same = 1", q(OVERLAY))).await;
    t.lan.hold_scans(true);
    tab.click(&button(OVERLAY, SCAN)).await;
    let busy = button(OVERLAY, "Scanning…");
    tab.must(
        format!("({busy})?.disabled === true"),
        "does not say it scans",
    )
    .await;
    tab.escape().await;
    tab.press_beside().await;
    let closers = format!(
        "[...document.querySelectorAll('{OVERLAY} button')].every(b => b.disabled || b.textContent === 'Close')"
    );
    assert_eq!(tab.js(closers).await, true, "a button can be pressed");
    assert!(tab.form_is_open().await, "closed while it scans");

    t.lan.hold_scans(false);
    titled(&tab, FOUND).await;
    first_line(&tab, ": 2 meters found, 2 to add.").await;
    let same = format!(
        "{}.dataset.same === '1' && window.__same_page === 1",
        q(OVERLAY)
    );
    assert_eq!(tab.js(same).await, true, "not the same pop-up");
    for (mac, ip) in [(METER_MAC, METER_IP), (SECOND_MAC, SECOND_IP)] {
        let text = tab.js(format!("{}.textContent", q(&row(mac)))).await;
        let text = text.as_str().unwrap();
        for part in ["P110M", ip, mac, "New"] {
            assert!(text.contains(part), "{part} missing: {text}");
        }
    }
    chrome.close().await;
}

/// AS3-4: the meters are added one after another, a refusal is at its own meter, and the list says
/// each time what is left.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_4_meters_are_added_one_after_another(app: Application) {
    let Some(chrome) = chrome("f019_as3_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let meters = two_new_meters(&t).await;
    let third = "AA:BB:CC:DD:EE:03";
    t.add_meter("192.168.1.52", third);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&meters).await;
    scan(&tab).await;

    tab.choose(&machine_of(METER_MAC), "Washer 1").await;
    tab.click(&button(&row(METER_MAC), "Add this meter")).await;
    first_line(&tab, ": 3 meters found, 2 to add.").await;
    let added = tab.js(format!("{}.textContent", q(&row(METER_MAC)))).await;
    let added = added.as_str().unwrap();
    assert!(
        added.contains("Washer 1") && added.contains("Registered"),
        "{added}"
    );
    assert_eq!(tab.js(on_the_page(METER_MAC)).await, true);

    // Another shop adds the second one while the list is open.
    let other = t.create_shop("Other").await;
    let account = t.create_account(other, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.scan(other, account).await.assert_ok();
    t.register(other, account, SECOND_MAC, None)
        .await
        .assert_status(201);
    tab.click(&button(&row(SECOND_MAC), "Add this meter")).await;
    let refused = format!(
        "[...document.querySelectorAll('{OVERLAY} [role=alert]')].map(e => e.closest('li')?.dataset.mac).join() === {SECOND_MAC:?}"
    );
    tab.must(refused, "no refusal at that meter alone").await;

    tab.click(&button(&row(third), "Add this meter")).await;
    first_line(&tab, ": 3 meters found, 1 to add.").await;
    tab.click(&button(OVERLAY, "Done")).await;
    tab.form_closed().await;
    assert_eq!(tab.js(on_the_page(third)).await, true);
    focused(&tab, &button("main", SCAN), SCAN).await;
    chrome.close().await;
}

/// AS3-5: a meter on another subnet is not found, and Scan again has the address as typed.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_5_a_meter_on_another_subnet_is_scanned_by_its_address(app: Application) {
    let Some(chrome) = chrome("f019_as3_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let far = "172.27.50.9";
    t.add_meter(far, METER_MAC);
    t.lan.beyond_broadcast(far);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    scan(&tab).await;
    let words = tab.js(format!("{}.textContent", q(OVERLAY))).await;
    let words = words.as_str().unwrap();
    assert!(words.contains("No meters found."), "{words}");
    assert!(words.contains("Scan it by its IP address"), "{words}");

    tab.click(&button(OVERLAY, "Scan again")).await;
    titled(&tab, SCAN).await;
    focused(&tab, &q("#scan-target"), "IP address").await;
    tab.type_keys(far).await;
    tab.enter().await;
    titled(&tab, FOUND).await;
    first_line(&tab, ": 1 meter found, 1 to add.").await;
    tab.click(&button(OVERLAY, "Scan again")).await;
    titled(&tab, SCAN).await;
    assert_eq!(
        tab.js("document.querySelector('#scan-target').value").await,
        far
    );
    chrome.close().await;
}

/// AS3-6: a refused password is entered again on the way, and the scan has what was typed.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_6_a_refused_password_is_entered_there(app: Application) {
    let Some(chrome) = chrome("f019_as3_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.create_account(shop, "other@example.com", TAPO_PASSWORD)
        .await;
    t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let changed = "changed-in-the-app-1";
    t.add_meter(METER_IP, METER_MAC)
        .set(|p| p.password = changed.into());
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.open_form(&button("main", SCAN), SCAN).await;
    tab.choose("scan-account", TAPO_USERNAME).await;
    tab.fill("#scan-target", METER_IP).await;
    tab.click(&button(OVERLAY, SCAN)).await;
    titled(&tab, &format!("New password for {TAPO_USERNAME}")).await;
    let told = format!("{}?.textContent", q(&format!("{OVERLAY} [role=alert]")));
    assert_eq!(
        tab.js(told).await,
        "The meters refused this account's password. Save the new one, then scan again."
    );
    focused(&tab, &q("#scan-password"), "Password").await;

    tab.type_keys(changed).await;
    tab.enter().await;
    titled(&tab, SCAN).await;
    let saved = format!("{}?.textContent", q(&format!("{OVERLAY} [role=status]")));
    assert_eq!(tab.js(saved).await, "Password saved.");
    focused(&tab, &button(OVERLAY, SCAN), "the scan button").await;
    let account = tab
        .js("document.querySelector('#scan-account').textContent")
        .await;
    assert_eq!(account, TAPO_USERNAME);
    assert_eq!(
        tab.js("document.querySelector('#scan-target').value").await,
        METER_IP
    );
    tab.enter().await;
    titled(&tab, FOUND).await;
    first_line(&tab, ": 1 meter found, 1 to add.").await;
    chrome.close().await;
}

/// AS3-7: adding by hand keeps what was typed after a mistake, and closes once saved.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_7_a_meter_is_added_by_hand(app: Application) {
    let Some(chrome) = chrome("f019_as3_7").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let meters = two_new_meters(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&meters).await;

    tab.open_form(&button("main", "Add by hand"), "Add a meter by hand")
        .await;
    tab.fill("#meter-mac", "not a MAC").await;
    tab.fill("#meter-ip", METER_IP).await;
    tab.choose("meter-driver", FAKE_DRIVER).await;
    tab.choose("meter-account", TAPO_USERNAME).await;
    tab.choose("meter-machine", "Dryer 2").await;
    tab.click(&button(OVERLAY, "Add the meter")).await;
    tab.must(
        "document.querySelector('#meter-mac').getAttribute('aria-invalid') === 'true'",
        "no mistake at the MAC address",
    )
    .await;
    assert_eq!(
        tab.js("document.querySelector('#meter-ip').value").await,
        METER_IP
    );
    let machine = tab
        .js("document.querySelector('#meter-machine').textContent")
        .await;
    assert_eq!(machine, "Dryer 2");

    tab.fill("#meter-mac", METER_MAC).await;
    tab.click(&button(OVERLAY, "Add the meter")).await;
    tab.form_closed().await;
    tab.must(on_the_page(METER_MAC), "the meter is not in the list")
        .await;
    tab.must(
        "document.body.textContent.includes('Meter added to Dryer 2.')",
        "not told where it was added",
    )
    .await;
    chrome.close().await;
}

/// A machine that was chosen and not saved is not lost without a word, and the list of meters found
/// is gone when the page is loaded again.
#[laravel::test(app = browser_common::create)]
async fn f019_us3_a_chosen_machine_is_not_lost_without_a_word(app: Application) {
    let Some(chrome) = chrome("f019_us3_a_chosen_machine").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let meters = two_new_meters(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&meters).await;
    tab.open_form(&button("main", SCAN), SCAN).await;
    tab.fill("#scan-target", METER_IP).await;
    tab.enter().await;
    titled(&tab, FOUND).await;

    tab.choose(&machine_of(METER_MAC), "Washer 1").await;
    tab.escape().await;
    tab.asks(THROW_AWAY).await;
    tab.answer("Keep editing").await;
    titled(&tab, FOUND).await;
    let chosen = tab
        .js(format!(
            "document.getElementById({:?}).textContent",
            machine_of(METER_MAC)
        ))
        .await;
    assert_eq!(chosen, "Washer 1");

    tab.click(&button(OVERLAY, "Scan again")).await;
    tab.asks(THROW_AWAY).await;
    tab.answer("Throw away").await;
    titled(&tab, SCAN).await;
    assert_eq!(
        tab.js("document.querySelector('#scan-target').value").await,
        METER_IP
    );
    focused(&tab, &q("#scan-target"), "IP address").await;

    tab.enter().await;
    titled(&tab, FOUND).await;
    tab.open(&meters).await;
    assert!(!tab.form_is_open().await, "the list is still there");
    chrome.close().await;
}

/// AS3-8: the next step of an Offline machine opens the scan form, once.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_8_the_next_step_of_an_offline_machine_opens_the_scan(app: Application) {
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
    let link = q("a[href$='/meters#scan']");
    let shown = tab.wait_for(format!("{link} !== null"), GAP_WITHIN).await;
    assert!(shown.is_some(), "no next step");

    tab.click(&link).await;
    titled(&tab, SCAN).await;
    let at = "location.pathname.endsWith('/meters') && location.hash === ''";
    tab.must(at, "#scan is still in the address").await;
    focused(&tab, &q("#scan-target"), "IP address").await;
    tab.click(&button(OVERLAY, "Cancel")).await;
    tab.form_closed().await;

    tab.js("location.reload()").await;
    tab.must(
        format!(
            "window.__same_page === undefined && {} != null",
            button("main", SCAN)
        ),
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
    tab.must(
        format!("{at} && {} != null", button("main", SCAN)),
        "not on Meters again",
    )
    .await;
    tab.still().await;
    assert!(!tab.form_is_open().await, "opened by going back to it");
    chrome.close().await;
}

/// AS3-8: the scan needs an account, so without one its address opens Meters alone.
#[laravel::test(app = browser_common::create)]
async fn f019_as3_8_without_an_account_nothing_opens(app: Application) {
    let Some(chrome) = chrome("f019_as3_8_no_account").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/meters#scan")).await;
    tab.must(
        format!(
            "location.hash === '' && {} != null",
            button("main", "Add account")
        ),
        "#scan is still in the address",
    )
    .await;
    assert!(!tab.form_is_open().await);
    chrome.close().await;
}

/// SC-002: from an empty Meters page to a meter that is added, never leaving it.
#[laravel::test(app = browser_common::create)]
async fn f019_sc002_account_scan_and_meter_on_one_page(app: Application) {
    let Some(chrome) = chrome("f019_sc002").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.add_meter(METER_IP, METER_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;
    tab.js(LEAVES).await;

    tab.open_form(&button("main", "Add account"), "Add account")
        .await;
    tab.fill("#account-username", TAPO_USERNAME).await;
    tab.fill("#account-password", TAPO_PASSWORD).await;
    tab.click(&button(OVERLAY, "Add the account")).await;
    tab.form_closed().await;
    scan(&tab).await;
    tab.click(&button(&row(METER_MAC), "Add this meter")).await;
    first_line(&tab, ": 1 meter found.").await;
    tab.click(&button(OVERLAY, "Done")).await;
    tab.form_closed().await;
    assert_eq!(tab.js(on_the_page(METER_MAC)).await, true);
    assert_eq!(tab.js("window.__left").await, 0, "left the page");
    chrome.close().await;
}

/// Counts in `window.__left` each time another page is shown.
const LEAVES: &str = "(() => { window.__left = 0; const meters = location.pathname;
    document.addEventListener('inertia:navigate', () => { if (location.pathname !== meters) window.__left++; }); })()";

#[laravel::test(app = browser_common::create)]
async fn f019_sc002_the_same_by_keyboard_alone(app: Application) {
    let Some(chrome) = chrome("f019_sc002_keyboard").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.add_meter(METER_IP, METER_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;
    tab.js(LEAVES).await;

    tab.tab_to(&button("main", "Add account")).await;
    tab.enter().await;
    titled(&tab, "Add account").await;
    tab.tab_to(&q("#account-username")).await;
    tab.type_keys(TAPO_USERNAME).await;
    tab.tab_to(&q("#account-password")).await;
    tab.type_keys(TAPO_PASSWORD).await;
    tab.enter().await;
    tab.form_closed().await;

    tab.tab_to(&button("main", SCAN)).await;
    tab.enter().await;
    titled(&tab, SCAN).await;
    tab.enter().await;
    titled(&tab, FOUND).await;
    tab.tab_to(&button(&row(METER_MAC), "Add this meter")).await;
    tab.enter().await;
    first_line(&tab, ": 1 meter found.").await;
    tab.tab_to(&button(OVERLAY, "Done")).await;
    tab.enter().await;
    tab.form_closed().await;
    assert_eq!(tab.js(on_the_page(METER_MAC)).await, true);
    focused(&tab, &button("main", SCAN), SCAN).await;
    assert_eq!(tab.js("window.__left").await, 0, "left the page");
    chrome.close().await;
}

/// SC-003: a found meter took two presses, one by hand one, and a new password two.
#[laravel::test(app = browser_common::create)]
async fn f019_sc003_at_most_one_press_more_than_before(app: Application) {
    let Some(chrome) = chrome("f019_sc003").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let meters = two_new_meters(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&meters).await;
    let count = "window.__presses = 0; document.addEventListener('click', e => { if (e.isTrusted) window.__presses++; }, true)";
    tab.js(count).await;
    let presses = async || {
        let n = tab.js("window.__presses").await;
        tab.js("window.__presses = 0").await;
        n.as_i64().unwrap()
    };

    scan(&tab).await;
    tab.click(&button(&row(METER_MAC), "Add this meter")).await;
    first_line(&tab, ": 2 meters found, 1 to add.").await;
    assert!(presses().await <= 3, "a found meter");
    tab.click(&button(OVERLAY, "Done")).await;
    tab.form_closed().await;
    presses().await;

    tab.open_form(&button("main", "Add by hand"), "Add a meter by hand")
        .await;
    tab.fill("#meter-mac", SECOND_MAC).await;
    tab.click(&button(OVERLAY, "Add the meter")).await;
    tab.form_closed().await;
    tab.must(on_the_page(SECOND_MAC), "not added").await;
    assert!(presses().await <= 2, "a meter by hand");

    let title = format!("New password for {TAPO_USERNAME}");
    tab.open_form(&button("main", "New password"), &title).await;
    tab.fill(
        &format!("{OVERLAY} input[name=password]"),
        "another-password-1",
    )
    .await;
    tab.click(&button(OVERLAY, "Save the password")).await;
    tab.form_closed().await;
    assert!(presses().await <= 3, "a new password");
    chrome.close().await;
}

/// SC-004: with a list longer than the window, no form of Meters moves the page behind it.
#[laravel::test(app = browser_common::create)]
async fn f019_sc004_nothing_on_meters_moves_behind_a_form(app: Application) {
    let Some(chrome) = chrome("f019_sc004").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = a_full_shop(&t).await;
    let more: Vec<String> = (2..=6).map(|i| format!("AA:BB:CC:DD:EE:0{i}")).collect();
    for (i, mac) in more.iter().enumerate() {
        t.add_meter(&format!("192.168.1.{}", 60 + i), mac);
    }
    t.scan(f.shop, f.account).await.assert_ok();
    for mac in &more[1..] {
        t.register(f.shop, f.account, mac, None)
            .await
            .assert_status(201);
    }
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;
    for (width, height) in [(1280, 480), (360, 560)] {
        tab.resize(width, height).await;
        for (opener, title) in [
            ("Add account", "Add account"),
            ("New password", ""),
            (SCAN, SCAN),
            ("Add by hand", "Add a meter by hand"),
        ] {
            let opener = button("main", opener);
            tab.bring_to_centre(&opener).await;
            let before = tab.places().await;
            tab.click(&opener).await;
            tab.must(format!("{} !== null", q(OVERLAY)), "no form")
                .await;
            tab.still().await;
            assert_eq!(tab.places().await, before, "{title} at {width}: moved");
            if title == SCAN {
                tab.click(&button(OVERLAY, SCAN)).await;
                titled(&tab, FOUND).await;
                assert_eq!(tab.places().await, before, "{FOUND} at {width}: moved");
                tab.click(&button(OVERLAY, "Done")).await;
            } else {
                tab.click(&button(OVERLAY, "Cancel")).await;
            }
            tab.form_closed().await;
            assert_eq!(tab.places().await, before, "{title} at {width}: closing");
        }
    }
    chrome.close().await;
}
