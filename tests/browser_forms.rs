//! The owner's forms in a real browser (005 US1, US3, SC-005, FR-022): scanning and adding meters,
//! switching one off and moving one through their confirms, a double-click sent once, a busy
//! scan button, and no password left in the browser.

use laravel::str::Uuid;
mod browser_common;

use app::actions::accounts;
use app::models::AccountStatus;
use app::support::fake::FAKE_DRIVER;
use browser_common::*;
use laravel::testing::prelude::*;

const SECOND_MAC: &str = "AA:BB:CC:DD:EE:02";
const SECOND_IP: &str = "192.168.1.51";
const TYPED_PASSWORD: &str = "typed-in-the-browser-1";

/// Owner, shop "Main" with an account and machine "Washer 1", no meter yet; two meters on the LAN.
async fn two_meters_on_the_lan(t: &Api) -> (Uuid, Uuid) {
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.create_machine(shop, "Washer 1").await;
    t.add_meter(METER_IP, METER_MAC);
    t.add_meter(SECOND_IP, SECOND_MAC);
    (shop, account)
}

fn registered(mac: &str) -> String {
    format!("SELECT count(*) FROM meters WHERE mac = '{mac}'")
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
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;

    let row = format!("#account-{}", f.account);
    let title = format!("New password for {TAPO_USERNAME}");
    tab.open_form(&button(&row, "New password"), &title).await;
    tab.fill(&format!("{row}-password"), TYPED_PASSWORD).await;
    tab.click(&button(OVERLAY, "Save the password")).await;
    tab.form_closed().await;

    for path in owner_pages(&app, &f).await {
        tab.open(&path).await;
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
    tab.open_form(&button("main", "Add machine"), "Add machine")
        .await;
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
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;
    tab.open_form(&button("main", "Scan the network"), "Scan the network")
        .await;
    tab.hold_writes(1500).await;

    tab.click(&button(OVERLAY, "Scan the network")).await;
    let submit = q(&format!("{OVERLAY} button[type=submit]"));
    let busy = format!(
        "(b => b !== null && b.textContent === 'Scanning…' && b.getAttribute('aria-busy') === 'true' && b.disabled)({submit})"
    );
    let within = std::time::Duration::from_secs(1);
    let shown = tab.wait_for(busy, within).await;
    let html = tab.js(format!("{submit}?.outerHTML")).await;
    assert!(shown.is_some(), "no busy label: {html}");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as1_6_as1_8_scan_then_add_a_found_meter_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_as1_6_as1_8_scan_then_add_a_found_meter_in_the_browser").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (shop, _) = two_meters_on_the_lan(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.open_form(&button("main", "Scan the network"), "Scan the network")
        .await;
    tab.click(&button(OVERLAY, "Scan the network")).await;
    let both = "document.querySelectorAll('li[data-mac]').length === 2";
    tab.must(both, "scan did not list both meters").await;
    tab.click(&q(&format!(
        "li[data-mac='{METER_MAC}'] button[type=submit]"
    )))
    .await;
    assert_eq!(eventually(&registered(METER_MAC), 1).await, 1);
    assert_eq!(count("meters").await, 1);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_register_by_hand_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_register_by_hand_in_the_browser").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let (shop, _) = two_meters_on_the_lan(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{shop}/meters")).await;

    tab.open_form(&button("main", "Add by hand"), "Add a meter by hand")
        .await;
    tab.fill("#meter-mac", &SECOND_MAC.to_lowercase()).await;
    tab.fill("#meter-ip", SECOND_IP).await;
    tab.choose("meter-driver", FAKE_DRIVER).await;
    tab.choose("meter-account", TAPO_USERNAME).await;
    tab.click(&button(OVERLAY, "Add the meter")).await;
    assert_eq!(eventually(&registered(SECOND_MAC), 1).await, 1);
    assert_eq!(count("meters").await, 1);
    let listed = format!("document.querySelector('main').textContent.includes({SECOND_MAC:?})");
    tab.must(listed, "meter not listed").await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_disable_a_meter_through_its_confirm_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_disable_a_meter_through_its_confirm_in_the_browser").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;

    tab.click(&button(&format!("#meter-{}", f.device), "Disable"))
        .await;
    tab.must(
        "document.querySelector('[role=alertdialog]') !== null",
        "no confirm",
    )
    .await;
    tab.click(&button("[role=alertdialog]", "Disable meter"))
        .await;
    tab.must(
        "document.querySelector('[role=alertdialog]') === null",
        "confirm stayed open",
    )
    .await;
    let enabled = format!("SELECT enabled FROM meters WHERE id = '{}'", f.device);
    assert_eq!(eventually(&enabled, 0).await, 0);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as3_2_move_meter_through_the_confirm_in_the_browser(app: Application) {
    let Some(chrome) = chrome("f005_as3_2_move_meter_through_the_confirm_in_the_browser").await
    else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let b = t.create_machine(f.shop, "Washer 2").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;

    tab.open_form(&button("main", "Edit Washer 2"), "Edit Washer 2")
        .await;
    tab.choose(
        &format!("machine-{b}-meter"),
        &format!("{METER_MAC} — on Washer 1"),
    )
    .await;
    tab.click(&button(OVERLAY, "Move the meter here")).await;
    let asked = "document.querySelector('[role=alertdialog]')?.textContent.includes('It is on Washer 1 now.') === true";
    tab.must(asked, "no move confirm").await;
    tab.click(&button("[role=alertdialog]", "Move the meter"))
        .await;

    let holder = format!(
        "SELECT count(*) FROM machine_channels WHERE channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{}') AND machine_id = '{b}' AND to_ms IS NULL",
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

    tab.click(&q("nav a[href$='/held']")).await;
    let accept = button("main", "Accept");
    tab.must(format!("{accept} != null"), "no held record")
        .await;
    tab.click(&accept).await;
    let told = "location.pathname.endsWith('/held') && document.querySelector('main').textContent.includes('Say why.')";
    tab.must(told, "the error is not shown on the page").await;
    chrome.close().await;
}

/// A machine's details and its meter are two parts of one form. Saving either keeps it open, and Done
/// asks about a part that is not saved.
#[laravel::test(app = browser_common::create)]
async fn f016_as4_2_a_machine_and_its_meter_in_one_form(app: Application) {
    let Some(chrome) = chrome("f016_as4_2").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let b = t.create_machine(f.shop, "Washer 2").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;

    tab.open_form(&button("main", "Edit Washer 2"), "Edit Washer 2")
        .await;
    tab.fill(&format!("#machine-{b}-name"), "Washer 9").await;
    tab.click(&button(OVERLAY, "Save")).await;
    let renamed = format!("SELECT count(*) FROM machines WHERE id = '{b}' AND name = 'Washer 9'");
    assert_eq!(eventually(&renamed, 1).await, 1, "not renamed");
    let title = format!(
        "{}?.textContent === 'Edit Washer 9'",
        q(&format!("{OVERLAY} [data-slot$=-title]"))
    );
    tab.must(title, "closed, or with the old name").await;

    let meter = format!("machine-{b}-meter");
    tab.choose(&meter, &format!("{METER_MAC} — on Washer 1"))
        .await;
    tab.click(&button(OVERLAY, "Done")).await;
    tab.asks("Throw away your changes?").await;
    tab.answer("Keep editing").await;
    tab.still().await;

    let here =
        format!("SELECT count(*) FROM machine_channels WHERE machine_id = '{b}' AND to_ms IS NULL");
    tab.click(&button(OVERLAY, "Move the meter here")).await;
    tab.asks("Move this meter to Washer 9?").await;
    tab.answer("Move the meter").await;
    assert_eq!(eventually(&here, 1).await, 1, "not moved");
    assert!(tab.form_is_open().await, "closed after the meter");

    // Both parts are saved, so Done has nothing to ask.
    tab.still().await;
    tab.must(
        format!("{}?.disabled === false", button(OVERLAY, "Done")),
        "still saving",
    )
    .await;
    tab.click(&button(OVERLAY, "Done")).await;
    tab.form_closed().await;
    let shown =
        format!("document.getElementById('machine-{b}').textContent.includes('{METER_MAC}')");
    tab.must(shown, "the meter is not on the page").await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as4_3_a_meter_of_another_machine_moves_after_a_yes(app: Application) {
    let Some(chrome) = chrome("f016_as4_3").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let b = t.create_machine(f.shop, "Washer 2").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/machines", f.shop)).await;
    tab.open_form(&button("main", "Edit Washer 2"), "Edit Washer 2")
        .await;
    tab.choose(
        &format!("machine-{b}-meter"),
        &format!("{METER_MAC} — on Washer 1"),
    )
    .await;

    let here =
        format!("SELECT count(*) FROM machine_channels WHERE machine_id = '{b}' AND to_ms IS NULL");
    tab.click(&button(OVERLAY, "Move the meter here")).await;
    tab.asks("Move this meter to Washer 2?").await;
    assert!(tab.form_is_open().await, "not asked over the form");
    tab.answer("Cancel").await;
    assert_eq!(scalar(&here).await, 0, "moved without a yes");
    tab.still().await;
    tab.click(&button(OVERLAY, "Move the meter here")).await;
    tab.asks("Move this meter to Washer 2?").await;
    tab.answer("Move the meter").await;
    assert_eq!(eventually(&here, 1).await, 1, "not moved");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as4_4_the_code_stays_until_it_is_closed(app: Application) {
    let Some(chrome) = chrome("f016_as4_4").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/devices", f.shop)).await;

    for way_out in ["Done", "Close"] {
        tab.open_form(&button("main", "Enrol a device"), "Enrol a device")
            .await;
        tab.fill("#phone-name", "Counter phone").await;
        tab.click(&button(OVERLAY, "Show a code")).await;
        let shown = format!(
            "(form => form?.querySelector('[role=img][aria-label=\"QR code to enrol Counter phone\"] svg') != null
               && form.textContent.includes('Works once, until')
               && /([0-9A-Fa-f]{{4}} ){{7}}/.test(form.textContent))({})",
            q(OVERLAY)
        );
        tab.must(&shown, "no code, picture or fingerprint").await;
        tab.escape().await;
        tab.press_beside().await;
        tab.still().await;
        assert_eq!(tab.js(&shown).await, true, "the code was closed");
        tab.click(&button(OVERLAY, way_out)).await;
        tab.form_closed().await;
    }
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as4_5_reverse_and_void_ask_no_second_question(app: Application) {
    let Some(chrome) = chrome("f016_as4_5").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let forms = owner_forms(&f).await;
    // The factories stamp the shift with real time, past this clock, which stands still.
    t.clock.advance(60_000);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    for (save, done, count) in [
        ("Reverse", "SELECT count(*) FROM stock_entries", 2),
        (
            "Void sale",
            "SELECT count(*) FROM void_decisions WHERE outcome = 'approve'",
            1,
        ),
    ] {
        let form = forms.iter().find(|form| form.save == save).unwrap();
        tab.open(&form.path).await;
        tab.open_form(&form.opener, &form.title).await;
        tab.fill(&form.needs, "Counted twice").await;
        tab.click(&button(OVERLAY, save)).await;
        assert_eq!(eventually(done, count).await, count, "{save}: not done");
        tab.form_closed().await;
    }
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as4_6_a_refused_account_says_so_in_its_row(app: Application) {
    let Some(chrome) = chrome("f016_as4_6").await else {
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
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/meters", f.shop)).await;
    let row = format!("[id=\"account-{account}\"]");
    let said = format!(
        "{}.textContent.includes('Password needs re-entry')",
        q(&row)
    );
    tab.must(said, "the row does not say it was refused").await;
    assert_eq!(
        tab.js("document.querySelector('form [type=password]') === null")
            .await,
        true,
        "a form opened by itself"
    );
    let title = format!("New password for {refused}");
    tab.open_form(&button(&row, "New password"), &title).await;
    chrome.close().await;
}

/// 016 FR-024 and FR-026: an empty list offers its first entry and opens nothing by itself, and a
/// refused form keeps everything typed except the passwords.
#[laravel::test(app = browser_common::create)]
async fn f016_fr024_a_refused_form_keeps_all_but_the_password(app: Application) {
    let Some(chrome) = chrome("f016_fr024").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in("/system").await;
    for page in ["machines", "meters", "attendants", "devices"] {
        tab.open(&format!("/shops/{shop}/{page}")).await;
        assert!(!tab.form_is_open().await, "{page}: a form opened by itself");
        let empty = "document.querySelector('main [data-slot=empty] button') !== null
            && document.querySelector('main form') === null";
        assert_eq!(tab.js(empty).await, true, "{page}: no first entry offered");
    }

    tab.open(&format!("/shops/{shop}/attendants")).await;
    tab.open_form(&button("main", "Add attendant"), "Add attendant")
        .await;
    tab.fill("#attendant-username", "jun").await;
    tab.fill("#attendant-password", "test-attendant-1").await;
    tab.fill("#attendant-confirm", "another-one-1").await;
    tab.click(&button(OVERLAY, "Add the attendant")).await;
    let refused =
        "document.querySelector('#attendant-confirm')?.getAttribute('aria-invalid') === 'true'
        || document.querySelector('#attendant-password')?.getAttribute('aria-invalid') === 'true'";
    tab.must(refused, "not refused").await;
    let values = "['username', 'password', 'confirm'].map(f => document.querySelector('#attendant-' + f).value)";
    assert_eq!(tab.js(values).await, json!(["jun", "", ""]));
    chrome.close().await;
}
