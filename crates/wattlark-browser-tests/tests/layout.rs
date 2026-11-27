//! 005 cross-cutting checks in a real browser (T041): secrets in browser storage, phone-width
//! layout and accessibility, keyboard-only use, double submits, busy labels and live regions.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::emulation::SetDeviceMetricsOverrideParams;
use chromiumoxide::cdp::browser_protocol::fetch::{
    self, ContinueRequestParams, EventRequestPaused, RequestPattern,
};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    InsertTextParams, MouseButton,
};
use futures::StreamExt;
use wattlark_browser_tests::{PLUG_IP, PLUG_MAC, Server, axe_source, browser, js, seed, wait_for};
use wattlark_drivers::DriverError;
use wattlark_drivers::fake::{Behaviour, PlugState};

const SEEDED_PASSWORD: &str = "plug-Secret-7f3a9c";
const TYPED_PASSWORD: &str = "typed-Secret-42b7e1";
const OWNER_PASSWORD: &str = "keyboard-owner-pass-1";
const WAIT: Duration = Duration::from_secs(10);

async fn key(page: &Page, key: &str, code: &str, vk: i64, text: Option<&str>) {
    let mut down = DispatchKeyEventParams::builder()
        .r#type(DispatchKeyEventType::KeyDown)
        .key(key)
        .code(code)
        .windows_virtual_key_code(vk)
        .native_virtual_key_code(vk);
    if let Some(t) = text {
        down = down.text(t);
    }
    page.execute(down.build().unwrap()).await.expect("key down");
    let up = DispatchKeyEventParams::builder()
        .r#type(DispatchKeyEventType::KeyUp)
        .key(key)
        .code(code)
        .windows_virtual_key_code(vk)
        .native_virtual_key_code(vk)
        .build()
        .unwrap();
    page.execute(up).await.expect("key up");
}

/// Presses Tab until `selector` has focus; panics when 80 presses do not reach it.
async fn tab_to(page: &Page, selector: &str) {
    let focused = format!("document.activeElement === document.querySelector({selector:?})");
    for _ in 0..80 {
        if js(page, &focused).await == true {
            return;
        }
        key(page, "Tab", "Tab", 9, None).await;
    }
    panic!("Tab never reached {selector}");
}

async fn type_text(page: &Page, text: &str) {
    page.execute(InsertTextParams::new(text))
        .await
        .expect("insert text");
}

async fn enter(page: &Page) {
    key(page, "Enter", "Enter", 13, Some("\r")).await;
}

/// Waits for the address to reach a path ending in `suffix`.
async fn arrive(page: &Page, suffix: &str) {
    let cond =
        format!("location.pathname.endsWith({suffix:?}) && document.readyState === 'complete'");
    assert!(
        wait_for(page, &cond, WAIT).await.is_some(),
        "never reached {suffix}; at {}",
        js(page, "location.href").await
    );
}

async fn fetch_json(page: &Page, path: &str) -> serde_json::Value {
    js(page, &format!("fetch({path:?}).then(r => r.json())")).await
}

fn shop_pages(shop: i64) -> Vec<String> {
    [
        "status", "machines", "plugs", "accounts", "events", "settings",
    ]
    .iter()
    .map(|s| format!("/shops/{shop}/{s}"))
    .chain(["/system".to_string(), "/shops/new".to_string()])
    .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn sc005_no_password_in_browser_storage() {
    let Some(chrome) = browser("sc005_no_password_in_browser_storage").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, 5).await;

    // Re-enter the account's password through the accounts form, as the owner would.
    page.goto(server.at(&format!("/shops/{}/accounts", s.shop)))
        .await
        .unwrap();
    js(
        &page,
        &format!(
            "(() => {{ const i = document.querySelector('form[action^=\"/accounts/\"] input[name=password]');
               i.value = {TYPED_PASSWORD:?}; i.form.requestSubmit(); }})()"
        ),
    )
    .await;
    arrive(&page, "/accounts").await;
    for path in shop_pages(s.shop) {
        page.goto(server.at(&path)).await.unwrap();
    }

    let stores = js(
        &page,
        "JSON.stringify([Object.entries(localStorage), Object.entries(sessionStorage), document.cookie])",
    )
    .await;
    let cookies = page.get_cookies().await.expect("cookies");
    let mut all = stores.as_str().unwrap().to_string();
    for c in &cookies {
        all.push_str(&format!(" {}={}", c.name, c.value));
    }
    assert!(!cookies.is_empty(), "no session cookie seen");
    for pw in [SEEDED_PASSWORD, TYPED_PASSWORD, "browser-owner-password-1"] {
        assert!(!all.contains(pw), "a password is kept in the browser");
    }
    chrome.close().await;
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sc006_phone_width_no_sideways_scroll_and_axe_clean() {
    let Some(chrome) = browser("sc006_phone_width_no_sideways_scroll_and_axe_clean").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    page.execute(SetDeviceMetricsOverrideParams::new(360, 800, 1.0, true))
        .await
        .expect("phone viewport");
    let s = seed(&server, &page, 5).await;
    let axe = axe_source();
    if axe.is_none() {
        eprintln!("SKIPPED axe checks: fixtures/axe.min.js is not vendored");
    }

    let mut pages = shop_pages(s.shop);
    pages.push(format!("/shops/{}/plugs#after-scan", s.shop));
    for path in pages {
        page.goto(server.at(&path)).await.unwrap();
        if path.ends_with("#after-scan") {
            // The scan results table, too.
            js(&page, "document.querySelector('#scan').requestSubmit()").await;
            assert!(
                wait_for(
                    &page,
                    "document.querySelector('.scan-results') !== null",
                    WAIT
                )
                .await
                .is_some(),
                "no scan results"
            );
        }
        let width = js(&page, "window.innerWidth").await;
        assert_eq!(width, 360, "{path}");
        let fits = js(
            &page,
            "document.documentElement.scrollWidth <= document.documentElement.clientWidth",
        )
        .await;
        assert_eq!(fits, true, "{path} scrolls sideways at 360 px");

        if let Some(src) = &axe {
            if js(&page, "typeof axe").await != "object" {
                page.evaluate(src.as_str()).await.expect("load axe");
            }
            let r = js(
                &page,
                "axe.run(document).then(r => ({ checked: r.passes.length, bad: r.violations
                   .filter(v => v.impact === 'serious' || v.impact === 'critical')
                   .map(v => v.id + ': ' + v.nodes.map(n => n.target.join(' ')).join(', ')) }))",
            )
            .await;
            assert!(
                r["checked"].as_u64().unwrap_or(0) > 0,
                "{path}: axe ran no rules: {r}"
            );
            assert_eq!(r["bad"], serde_json::json!([]), "{path}: axe {r}");
        }
    }
    chrome.close().await;
    server.stop().await;
}

/// FR-019: US1 from setup to a registered plug with the keyboard alone.
#[tokio::test(flavor = "multi_thread")]
async fn fr019_keyboard_only_us1() {
    let Some(chrome) = browser("fr019_keyboard_only_us1").await else {
        return;
    };
    let server = Server::start().await;
    server.lan.add(
        PLUG_IP,
        PlugState::new(PLUG_MAC, "owner@example.com", TYPED_PASSWORD),
    );
    let page = chrome.browser.new_page(server.at("/setup")).await.unwrap();
    arrive(&page, "/setup").await;

    tab_to(&page, "#setup-login").await;
    type_text(&page, "owner").await;
    tab_to(&page, "#setup-password").await;
    type_text(&page, OWNER_PASSWORD).await;
    tab_to(&page, "#setup-password2").await;
    type_text(&page, OWNER_PASSWORD).await;
    enter(&page).await;
    arrive(&page, "/shops/new").await;

    tab_to(&page, "#shop-name").await;
    type_text(&page, "Main").await;
    enter(&page).await;
    arrive(&page, "/status").await;
    let shop = js(&page, "Number(location.pathname.split('/')[2])")
        .await
        .as_i64()
        .unwrap();

    tab_to(
        &page,
        &format!("nav.sections a[href='/shops/{shop}/machines']"),
    )
    .await;
    enter(&page).await;
    arrive(&page, "/machines").await;
    tab_to(&page, "#machine-name").await;
    type_text(&page, "Washer 1").await;
    enter(&page).await;
    assert!(
        wait_for(
            &page,
            "document.querySelector('form.assign') !== null",
            WAIT
        )
        .await
        .is_some(),
        "machine not added"
    );

    tab_to(
        &page,
        &format!("nav.sections a[href='/shops/{shop}/accounts']"),
    )
    .await;
    enter(&page).await;
    arrive(&page, "/accounts").await;
    tab_to(&page, "#account-login").await;
    type_text(&page, "owner@example.com").await;
    tab_to(&page, "#account-password").await;
    type_text(&page, TYPED_PASSWORD).await;
    enter(&page).await;
    assert!(
        wait_for(
            &page,
            "document.querySelector('form[action^=\"/accounts/\"]') !== null",
            WAIT
        )
        .await
        .is_some(),
        "account not added"
    );

    tab_to(
        &page,
        &format!("nav.sections a[href='/shops/{shop}/plugs']"),
    )
    .await;
    enter(&page).await;
    arrive(&page, "/plugs").await;
    tab_to(&page, "#scan button[type=submit]").await;
    enter(&page).await;
    assert!(
        wait_for(
            &page,
            &format!("document.querySelector('.scan-results tr[data-mac=\"{PLUG_MAC}\"] button') !== null"),
            WAIT
        )
        .await
        .is_some(),
        "plug not found by the scan"
    );
    tab_to(
        &page,
        &format!(".scan-results tr[data-mac='{PLUG_MAC}'] button[type=submit]"),
    )
    .await;
    enter(&page).await;
    let registered = format!(
        "fetch('/api/shops/{shop}/devices').then(r => r.json()).then(d => d.some(x => x.mac === {PLUG_MAC:?}))"
    );
    assert!(
        wait_for(&page, &registered, WAIT).await.is_some(),
        "plug not registered"
    );
    chrome.close().await;
    server.stop().await;
}

/// FR-022: a double-click on a submit button sends the form once. The first request is held
/// (CDP Fetch interception) so the second click lands while the submit is still pending, as on a
/// slow shop network.
#[tokio::test(flavor = "multi_thread")]
async fn fr022_double_click_submits_once() {
    let Some(chrome) = browser("fr022_double_click_submits_once").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, 5).await;
    let action = format!("/shops/{}/machines", s.shop);
    page.goto(server.at(&action)).await.unwrap();
    js(
        &page,
        "document.querySelector('#machine-name').value = 'Dryer 1'",
    )
    .await;

    let mut paused = page.event_listener::<EventRequestPaused>().await.unwrap();
    page.execute(
        fetch::EnableParams::builder()
            .pattern(RequestPattern::builder().url_pattern("*").build())
            .build(),
    )
    .await
    .unwrap();
    let posts = Arc::new(AtomicUsize::new(0));
    let (counted, held) = (posts.clone(), page.clone());
    let target = action.clone();
    let release = tokio::spawn(async move {
        while let Some(ev) = paused.next().await {
            if ev.request.method == "POST" && ev.request.url.ends_with(&target) {
                counted.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(700)).await;
            }
            let _ = held
                .execute(ContinueRequestParams::new(ev.request_id.clone()))
                .await;
        }
    });

    let button = page
        .find_element("form.add button[type=submit]")
        .await
        .unwrap();
    let at = button
        .scroll_into_view()
        .await
        .unwrap()
        .clickable_point()
        .await
        .unwrap();
    // Two clicks as a person double-clicks, the second while the first submit is held.
    for count in [1, 2] {
        if count == 2 {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        for t in [
            DispatchMouseEventType::MousePressed,
            DispatchMouseEventType::MouseReleased,
        ] {
            let ev = DispatchMouseEventParams::builder()
                .r#type(t)
                .x(at.x)
                .y(at.y)
                .button(MouseButton::Left)
                .click_count(count)
                .build()
                .unwrap();
            page.execute(ev).await.unwrap();
        }
    }
    assert!(
        wait_for(
            &page,
            "[...document.querySelectorAll('tbody tr')].some(r => r.textContent.includes('Dryer 1'))",
            WAIT
        )
        .await
        .is_some(),
        "machine not added"
    );
    tokio::time::sleep(Duration::from_millis(1000)).await;
    assert_eq!(
        posts.load(Ordering::SeqCst),
        1,
        "the form was sent more than once"
    );
    page.execute(fetch::DisableParams::default()).await.unwrap();
    release.abort();
    let machines = fetch_json(&page, &format!("/api/shops/{}/machines", s.shop)).await;
    let dryers = machines
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["name"] == "Dryer 1")
        .count();
    assert_eq!(dryers, 1);
    chrome.close().await;
    server.stop().await;
}

/// AS1-6: the scan button says it is working while the scan runs.
#[tokio::test(flavor = "multi_thread")]
async fn as1_6_scan_button_shows_busy_label() {
    let Some(chrome) = browser("as1_6_scan_button_shows_busy_label").await else {
        return;
    };
    let server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, 5).await;
    page.goto(server.at(&format!("/shops/{}/plugs", s.shop)))
        .await
        .unwrap();
    let r = js(
        &page,
        "(() => { const b = document.querySelector('#scan button[type=submit]');
           const want = b.dataset.busy; b.click();
           return [b.textContent, want, b.getAttribute('aria-busy')]; })()",
    )
    .await;
    assert_eq!(r[0], r[1], "{r}");
    assert!(r[0].as_str().unwrap().contains('…'), "{r}");
    assert_eq!(r[2], "true", "{r}");
    chrome.close().await;
    server.stop().await;
}

/// FR-019: the disconnected banner and a machine's state changes are announced.
#[tokio::test(flavor = "multi_thread")]
async fn fr019_live_regions() {
    let Some(chrome) = browser("fr019_live_regions").await else {
        return;
    };
    let mut server = Server::start().await;
    let page = chrome.browser.new_page("about:blank").await.unwrap();
    let s = seed(&server, &page, 5).await;
    page.goto(server.at(&format!("/shops/{}/status", s.shop)))
        .await
        .unwrap();
    let live =
        "el => el !== null && el.closest('[aria-live], [role=status], [role=alert]') !== null";

    let state = format!(
        "document.querySelector('tr[data-device=\"{}\"] .state')",
        s.device
    );
    assert_eq!(js(&page, &format!("({live})({state})")).await, true);
    server
        .lan
        .plug_at(PLUG_IP)
        .unwrap()
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("gone".into())));
    assert!(
        wait_for(
            &page,
            &format!("{state}.textContent.includes('Not recording')"),
            Duration::from_secs(15)
        )
        .await
        .is_some(),
        "gap not shown: {}",
        js(&page, &format!("{state}.textContent")).await
    );
    assert_eq!(js(&page, &format!("({live})({state})")).await, true);

    server.cut().await;
    assert!(
        wait_for(&page, "!document.getElementById('conn').hidden", WAIT)
            .await
            .is_some(),
        "no disconnected banner"
    );
    assert_eq!(
        js(&page, &format!("({live})(document.getElementById('conn'))")).await,
        true
    );
    server.resume().await;
    chrome.close().await;
    server.stop().await;
}
