//! The owner's forms in a real browser (005 US1, US3, SC-005, FR-022): scanning and adding plugs,
//! switching one off and moving one through their confirms, a double-click sent once, a busy
//! scan button, and no password left in the browser.

use laravel::str::Uuid;
mod browser_common;

use app::support::fake::FAKE_DRIVER;
use browser_common::*;
use laravel::testing::prelude::*;

const SECOND_MAC: &str = "AA:BB:CC:DD:EE:02";
const SECOND_IP: &str = "192.168.1.51";
const TYPED_PASSWORD: &str = "typed-in-the-browser-1";

/// Owner, shop "Main" with an account and machine "Washer 1", no plug yet; two plugs on the LAN.
async fn two_plugs_on_the_lan(t: &Api) -> (Uuid, Uuid) {
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.create_machine(shop, "Washer 1").await;
    t.add_plug(PLUG_IP, PLUG_MAC);
    t.add_plug(SECOND_IP, SECOND_MAC);
    (shop, account)
}

fn registered(mac: &str) -> String {
    format!("SELECT count(*) FROM devices WHERE mac = '{mac}'")
}

#[laravel::test(app = browser_common::create)]
async fn f005_sc005_no_password_in_browser_storage(app: Application) {
    let Some(chrome) = chrome("f005_sc005_no_password_in_browser_storage").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/accounts", f.shop)).await;

    let account = format!("#account-{}", f.account);
    tab.click(&q(&format!("{account} button[aria-controls]")))
        .await;
    tab.fill(&format!("{account} input[name=password]"), TYPED_PASSWORD)
        .await;
    tab.click(&button(&account, "Save the password")).await;
    let saved = format!(
        "{}?.value === ''",
        q(&format!("{account} input[name=password]"))
    );
    tab.must(saved, "password not saved").await;

    // The scan page is skipped: the plug refuses the password typed above.
    for path in owner_pages(&app, &f).await {
        if !path.ends_with("/scan") {
            tab.open(&path).await;
        }
    }
    let mut all = tab
        .js("JSON.stringify([Object.entries(localStorage), Object.entries(sessionStorage), document.cookie])")
        .await
        .as_str()
        .unwrap()
        .to_owned();
    let cookies = tab.page.get_cookies().await.expect("cookies");
    assert!(!cookies.is_empty(), "no session cookie seen");
    for c in &cookies {
        all.push_str(&format!(" {}={}", c.name, c.value));
    }
    for pw in [TAPO_PASSWORD, TYPED_PASSWORD, OWNER_PASSWORD] {
        assert!(!all.contains(pw), "a password is kept in the browser");
    }
    chrome.close().await;
}

/// FR-022: the request is held so the second click lands while the first submit is pending.
#[laravel::test(app = browser_common::create)]
async fn f005_fr022_double_click_submits_once(app: Application) {
    let Some(chrome) = chrome("f005_fr022_double_click_submits_once").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;
    if tab.js(format!("{} === null", q("#machine-name"))).await == true {
        tab.click(&button("main", "Add machine")).await;
    }
    tab.fill("#machine-name", "Dryer 1").await;
    tab.hold_writes(700).await;

    tab.double_click(&q("form:has(#machine-name) button[type=submit]"))
        .await;
    tab.must(
        "document.body.textContent.includes('Dryer 1 added.')",
        "machine not added",
    )
    .await;
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    let post = format!("POST /shops/{}/machines", f.shop);
    let writes = tab.js("window.__writes").await;
    let posts = writes.as_array().unwrap().iter().filter(|w| **w == *post);
    assert_eq!(
        posts.count(),
        1,
        "the form was sent more than once: {writes}"
    );
    let dryers = scalar("SELECT count(*) FROM machines WHERE name = 'Dryer 1'").await;
    assert_eq!(dryers, 1);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as1_6_scan_button_shows_busy_label(app: Application) {
    let Some(chrome) = chrome("f005_as1_6_scan_button_shows_busy_label").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/plugs", f.shop)).await;
    tab.hold_writes(1500).await;

    tab.click(&button("#scan", "Scan the network")).await;
    let busy = "(b => b !== null && b.textContent === 'Scanning…' && b.getAttribute('aria-busy') === 'true' && b.disabled)(document.querySelector('#scan button[type=submit]'))";
    let within = std::time::Duration::from_secs(1);
    let shown = tab.wait_for(busy, within).await;
    let html = tab
        .js("document.querySelector('#scan button[type=submit]')?.outerHTML")
        .await;
    assert!(shown.is_some(), "no busy label: {html}");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as1_6_as1_8_scan_then_add_a_found_plug_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_as1_6_as1_8_scan_then_add_a_found_plug_in_the_browser").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (shop, _) = two_plugs_on_the_lan(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/plugs")).await;

    tab.click(&button("#scan", "Scan the network")).await;
    let both = "location.pathname.endsWith('/plugs/scan') && document.querySelectorAll('li[data-mac]').length === 2";
    tab.must(both, "scan did not list both plugs").await;
    tab.click(&q(&format!(
        "li[data-mac='{PLUG_MAC}'] button[type=submit]"
    )))
    .await;
    assert_eq!(eventually(&registered(PLUG_MAC), 1).await, 1);
    assert_eq!(count("devices").await, 1);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_register_by_hand_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_register_by_hand_in_the_browser").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (shop, _) = two_plugs_on_the_lan(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/plugs")).await;

    tab.fill("#register-mac", &SECOND_MAC.to_lowercase()).await;
    tab.fill("#register-ip", SECOND_IP).await;
    tab.choose("register-driver", FAKE_DRIVER).await;
    tab.choose("register-account", TAPO_USERNAME).await;
    tab.click(&button("#register", "Add the plug")).await;
    assert_eq!(eventually(&registered(SECOND_MAC), 1).await, 1);
    assert_eq!(count("devices").await, 1);
    let listed = format!("document.querySelector('main').textContent.includes({SECOND_MAC:?})");
    tab.must(listed, "plug not listed").await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_disable_a_plug_through_its_confirm_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_disable_a_plug_through_its_confirm_in_the_browser").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/plugs", f.shop)).await;

    tab.click(&button(&format!("#plug-{}", f.device), "Disable"))
        .await;
    tab.must(
        "document.querySelector('[role=alertdialog]') !== null",
        "no confirm",
    )
    .await;
    tab.click(&button("[role=alertdialog]", "Disable plug"))
        .await;
    tab.must(
        "document.querySelector('[role=alertdialog]') === null",
        "confirm stayed open",
    )
    .await;
    let enabled = format!("SELECT enabled FROM devices WHERE id = '{}'", f.device);
    assert_eq!(eventually(&enabled, 0).await, 0);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as3_2_move_plug_through_the_confirm_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_as3_2_move_plug_through_the_confirm_in_the_browser").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let b = t.create_machine(f.shop, "Washer 2").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;

    let machine = format!("#machine-{b}");
    tab.click(&button(&machine, "Edit Washer 2")).await;
    tab.choose(
        &format!("machine-{b}-plug"),
        &format!("{PLUG_MAC} — on Washer 1"),
    )
    .await;
    tab.click(&button(&machine, "Move the plug here")).await;
    let asked = "document.querySelector('[role=alertdialog]')?.textContent.includes('It is on Washer 1 now.') === true";
    tab.must(asked, "no move confirm").await;
    tab.click(&button("[role=alertdialog]", "Move the plug"))
        .await;

    let holder = format!(
        "SELECT count(*) FROM machine_devices WHERE device_id = '{}' AND machine_id = '{b}' AND to_ms IS NULL",
        f.device
    );
    assert_eq!(eventually(&holder, 1).await, 1);
    tab.must(
        "document.querySelector('[role=alertdialog]') === null",
        "confirm stayed open",
    )
    .await;
    chrome.close().await;
}

/// The page is opened by its tab, not by its address: the server then knows it only from the form.
#[laravel::test(app = browser_common::create)]
async fn f013_as6_4_a_refused_answer_stays_on_the_held_records(app: Application) {
    let Some(chrome) = chrome("f013_as6_4_a_refused_answer_stays_on_the_held_records").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    owner_pages(&app, &f).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/shifts", f.shop)).await;

    tab.click(&q("nav a[href$='/held-records']")).await;
    let accept = button("main", "Accept");
    tab.must(format!("{accept} != null"), "no held record")
        .await;
    tab.click(&accept).await;
    let told = "location.pathname.endsWith('/held-records') && document.querySelector('main').textContent.includes('Say why.')";
    tab.must(told, "the error is not shown on the page").await;
    chrome.close().await;
}
