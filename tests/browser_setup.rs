//! First run and sign-in in a real browser (005 US1, AS6, SC-002, FR-019): the setup form, the
//! sign-in refusal, and from setup to a recording plug with the screens alone, by mouse and by
//! keyboard.

mod browser_common;

use app::models::{Machine, Plug};
use browser_common::*;
use laravel::testing::prelude::*;

const SHOP_STATUS: &str = "/^\\/shops\\/[0-9a-f-]{36}\\/status$/.test(location.pathname)";

#[laravel::test(app = browser_common::create)]
async fn f005_as1_1_setup_form_in_the_browser_refuses_a_mismatch_then_makes_the_owner(
    app: Application,
) {
    let Some(chrome) = chrome("f005_as1_1_setup_form_refuses_a_mismatch").await else {
        return;
    };
    let _t = Api::new(&app).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open("/setup").await;

    tab.fill("#setup-code", SETUP_CODE).await;
    tab.fill("#setup-username", OWNER_USERNAME).await;
    tab.fill("#setup-password", OWNER_PASSWORD).await;
    tab.fill("#setup-password2", "not-the-same-password").await;
    tab.click(&button("main", "Make the owner account")).await;
    tab.must(
        "document.body.textContent.includes('The two passwords do not match.')",
        "no mismatch error",
    )
    .await;
    assert_eq!(count("users").await, 0);
    // Passwords are not put back in the form.
    let kept = tab
        .js("document.getElementById('setup-password').value")
        .await;
    assert_eq!(kept, "");
    // The code is: it is long to type again (f023 AS1-3).
    let code = tab.js("document.getElementById('setup-code').value").await;
    assert_eq!(code, SETUP_CODE);

    tab.fill("#setup-password", OWNER_PASSWORD).await;
    tab.fill("#setup-password2", OWNER_PASSWORD).await;
    tab.click(&button("main", "Make the owner account")).await;
    tab.must(
        "location.pathname === '/shops/new'",
        "setup did not sign in",
    )
    .await;

    // AS1-3: the first shop becomes the current one.
    tab.fill("#shop-name", "Main").await;
    tab.click(&button("main", "Add the shop")).await;
    tab.must(SHOP_STATUS, "shop not created").await;
    let body = tab.js("document.body.innerText").await;
    assert!(body.as_str().unwrap().contains("Main"), "{body}");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_as6_wrong_password_in_the_browser_gets_the_generic_message_then_next_is_kept(
    app: Application,
) {
    let Some(chrome) = chrome("f005_as6_wrong_password_then_next_is_kept").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open(&format!("/shops/{shop}/events")).await;
    tab.must("location.pathname === '/login'", "not sent to sign in")
        .await;

    tab.fill("#login-username", OWNER_USERNAME).await;
    tab.fill("#login-password", "not-the-password").await;
    tab.click(&button("main", "Sign in")).await;
    tab.must(
        "document.body.textContent.includes('Sign-in failed. Check the username and password.')",
        "no generic refusal",
    )
    .await;
    let kept = tab
        .js("document.getElementById('login-password').value")
        .await;
    assert_eq!(kept, "");

    tab.fill("#login-password", OWNER_PASSWORD).await;
    tab.click(&button("main", "Sign in")).await;
    let next = format!("location.pathname === '/shops/{shop}/events'");
    tab.must(next, "next not kept").await;
    chrome.close().await;
}

/// SC-002: no command line, no JSON body, no file edit; every step is a click or a typed field.
#[laravel::test(app = browser_common::create)]
async fn f005_sc002_setup_to_a_recording_plug_with_the_screens_only(app: Application) {
    let Some(chrome) = chrome("f005_sc002_setup_to_a_recording_plug_with_the_screens_only").await
    else {
        return;
    };
    let t = Api::new(&app).await;
    t.recorder.start().await.unwrap();
    t.add_plug(PLUG_IP, PLUG_MAC);
    let _pump = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open("/setup").await;

    tab.fill("#setup-code", SETUP_CODE).await;
    tab.fill("#setup-username", OWNER_USERNAME).await;
    tab.fill("#setup-password", OWNER_PASSWORD).await;
    tab.fill("#setup-password2", OWNER_PASSWORD).await;
    tab.click(&button("main", "Make the owner account")).await;
    tab.must("location.pathname === '/shops/new'", "setup did not finish")
        .await;
    tab.fill("#shop-name", "Main").await;
    tab.click(&button("main", "Add the shop")).await;
    tab.must(SHOP_STATUS, "shop not created").await;
    let shop = tab.js("location.pathname.split('/')[2]").await;
    let shop = shop.as_str().expect("the shop id in the address");

    tab.open(&format!("/shops/{shop}/machines")).await;
    tab.open_form(&button("main", "Add machine"), "Add machine")
        .await;
    tab.fill("#machine-name", "Washer 1").await;
    tab.click(&button(OVERLAY, "Add the machine")).await;
    tab.must(
        "document.body.textContent.includes('Washer 1 added.')",
        "machine not added",
    )
    .await;
    let machine = Machine::query()
        .filter(Machine::name.eq("Washer 1".to_owned()))
        .first()
        .await
        .unwrap()
        .expect("the machine")
        .id;

    tab.open(&format!("/shops/{shop}/plugs")).await;
    tab.open_form(&button("main", "Add account"), "Add account")
        .await;
    tab.fill("#account-username", TAPO_USERNAME).await;
    tab.fill("#account-password", TAPO_PASSWORD).await;
    tab.click(&button(OVERLAY, "Add the account")).await;
    tab.must(
        "document.querySelector('li[id^=account-]') !== null",
        "account not added",
    )
    .await;

    tab.open(&format!("/shops/{shop}/plugs")).await;
    tab.open_form(&button("main", "Scan the network"), "Scan the network")
        .await;
    tab.click(&button(OVERLAY, "Scan the network")).await;
    let add = format!("li[data-mac='{PLUG_MAC}'] button[type=submit]");
    tab.click(&q(&add)).await;
    let device_sql = format!("SELECT count(*) FROM devices WHERE mac = '{PLUG_MAC}'");
    assert_eq!(eventually(&device_sql, 1).await, 1, "plug not registered");
    let device = Plug::query()
        .filter(Plug::mac.eq(PLUG_MAC.to_owned()))
        .first()
        .await
        .unwrap()
        .expect("the plug")
        .id;

    tab.open(&format!("/shops/{shop}/machines")).await;
    tab.open_form(&button("main", "Edit Washer 1"), "Edit Washer 1")
        .await;
    tab.choose(&format!("machine-{machine}-plug"), PLUG_MAC)
        .await;
    tab.click(&button(OVERLAY, "Put this plug on")).await;
    let assigned = format!(
        "document.getElementById('machine-{machine}').textContent.includes('Plug assigned')"
    );
    tab.must(assigned, "plug not put on the machine").await;

    tab.open(&format!("/shops/{shop}/status")).await;
    let card = format!("document.getElementById('device-{device}')");
    let recording = format!(
        "{card}?.dataset.state === 'recording' && /\\d W/.test({card}.textContent) && {card}.textContent.includes('Washer 1')"
    );
    let within = std::time::Duration::from_secs(10);
    assert!(
        tab.wait_for(&recording, within).await.is_some(),
        "not recording on the status page: {}",
        tab.js("document.querySelector('main').innerText").await
    );
    chrome.close().await;
}

/// FR-019: US1 from setup to a registered plug with the keyboard alone.
#[laravel::test(app = browser_common::create)]
async fn f005_fr019_keyboard_only_us1(app: Application) {
    let Some(chrome) = chrome("f005_fr019_keyboard_only_us1").await else {
        return;
    };
    let t = Api::new(&app).await;
    t.add_plug(PLUG_IP, PLUG_MAC);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open("/setup").await;

    for (field, text) in [
        ("#setup-code", SETUP_CODE),
        ("#setup-username", OWNER_USERNAME),
        ("#setup-password", OWNER_PASSWORD),
        ("#setup-password2", OWNER_PASSWORD),
    ] {
        tab.tab_to(&q(field)).await;
        tab.type_keys(text).await;
    }
    tab.enter().await;
    tab.must("location.pathname === '/shops/new'", "setup did not finish")
        .await;

    tab.tab_to(&q("#shop-name")).await;
    tab.type_keys("Main").await;
    tab.enter().await;
    tab.must(SHOP_STATUS, "shop not created").await;
    let shop = tab.js("location.pathname.split('/')[2]").await;
    let shop = shop.as_str().expect("the shop id in the address");

    let section = |nav: &str, page: &str| {
        q(&format!(
            "nav[aria-label={nav}] a[href$='/shops/{shop}/{page}']"
        ))
    };
    tab.tab_to(&section("Main", "machines")).await;
    tab.enter().await;
    tab.must(
        "location.pathname.endsWith('/machines')",
        "no machines page",
    )
    .await;
    tab.tab_to(&button("main", "Add machine")).await;
    tab.enter().await;
    tab.still().await;
    tab.tab_to(&q("#machine-name")).await;
    tab.type_keys("Washer 1").await;
    tab.enter().await;
    tab.must(
        "document.querySelector('li[id^=machine-]') !== null",
        "machine not added",
    )
    .await;
    tab.form_closed().await;

    tab.tab_to(&section("Setup", "plugs")).await;
    tab.enter().await;
    tab.must("location.pathname.endsWith('/plugs')", "no plugs page")
        .await;
    tab.tab_to(&button("main", "Add account")).await;
    tab.enter().await;
    tab.still().await;
    tab.tab_to(&q("#account-username")).await;
    tab.type_keys(TAPO_USERNAME).await;
    tab.tab_to(&q("#account-password")).await;
    tab.type_keys(TAPO_PASSWORD).await;
    tab.enter().await;
    tab.must(
        "document.querySelector('li[id^=account-]') !== null",
        "account not added",
    )
    .await;
    tab.form_closed().await;

    tab.tab_to(&button("main", "Scan the network")).await;
    tab.enter().await;
    tab.still().await;
    tab.tab_to(&button(OVERLAY, "Scan the network")).await;
    tab.enter().await;
    let add = q(&format!("li[data-mac='{PLUG_MAC}'] button[type=submit]"));
    tab.must(format!("{add} !== null"), "plug not found by the scan")
        .await;
    tab.tab_to(&add).await;
    tab.enter().await;
    let registered = format!("SELECT count(*) FROM devices WHERE mac = '{PLUG_MAC}'");
    assert_eq!(eventually(&registered, 1).await, 1, "plug not registered");
    chrome.close().await;
}
