//! 011 SC-006 in a real browser: ten machines running at once do not make the page stutter.

mod browser_common;

use browser_common::*;
use laravel::testing::prelude::*;

/// Counts the page's own frames for two seconds while `during` runs on each one, and gives the
/// 95th percentile of the time between them in ms.
fn frame_times(during: &str) -> String {
    format!(
        "new Promise(done => {{
            const times = []; let last = performance.now(); const start = last;
            const frame = (now) => {{
                times.push(now - last); last = now;
                ({during})(now - start);
                if (now - start < 2000) requestAnimationFrame(frame);
                else {{ times.sort((a, b) => a - b); done(times[Math.floor(times.length * 0.95)]); }}
            }};
            requestAnimationFrame(frame);
        }})"
    )
}

/// Frames further apart than this look like a stutter: under 20 a second.
const SMOOTH_MS: f64 = 50.0;

#[laravel::test(app = browser_common::create)]
async fn f011_sc006_ten_running_machines_scroll_and_type_smoothly(app: Application) {
    let Some(chrome) = chrome("f011_sc006").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let macs: Vec<String> = (1..=10)
        .map(|i| format!("AA:BB:CC:DD:EF:{i:02X}"))
        .collect();
    for (i, mac) in macs.iter().enumerate() {
        t.add_plug(&format!("192.168.1.{}", 101 + i), mac);
    }
    t.scan(shop, account).await.assert_ok();
    for (i, mac) in macs.iter().enumerate() {
        let machine = t.create_machine(shop, &format!("Washer {}", i + 1)).await;
        let plug = t.register(shop, account, mac, Some(machine)).await;
        plug.assert_status(201);
        let device = id(&plug);
        start_run(&t, (shop, machine, device), t.now()).await;
    }
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&format!("/shops/{shop}/status")).await;
    let moving = "new Set(document.getAnimations().filter(a => a.playState === 'running')
        .map(a => a.effect.target.closest('article')?.id)).size >= 10";
    tab.must(moving, "ten pictures do not move").await;

    let scroll = "(ms) => { const m = document.querySelector('main'); m.scrollTop = (ms / 2000) * (m.scrollHeight - m.clientHeight); }";
    let took = tab.js(frame_times(scroll)).await.as_f64().unwrap();
    assert!(took < SMOOTH_MS, "scrolling: {took} ms between frames");

    tab.resize(DESKTOP.0, DESKTOP.1).await;
    tab.open(&format!("/shops/{shop}/machines")).await;
    tab.must(moving_in_list(), "the side list does not move")
        .await;
    if tab
        .js("document.querySelector('#machine-name') === null")
        .await
        == true
    {
        tab.click(&button("main", "Add machine")).await;
    }
    tab.js("document.querySelector('#machine-name').focus()")
        .await;
    let typing = "() => { const i = document.querySelector('#machine-name');
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, i.value + 'a');
        i.dispatchEvent(new Event('input', { bubbles: true })); }";
    let took = tab.js(frame_times(typing)).await.as_f64().unwrap();
    assert!(took < SMOOTH_MS, "typing: {took} ms between frames");
    chrome.close().await;
}

fn moving_in_list() -> &'static str {
    "new Set(document.getAnimations().filter(a => a.playState === 'running')
        .map(a => a.effect.target.closest('nav[aria-label=\"Your machines\"] a')?.href)).size >= 10"
}
