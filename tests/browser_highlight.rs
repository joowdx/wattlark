//! 011 US5 in a real browser: sky, the third highlight. Green and amber are in `browser_look` and
//! `browser_a11y`. And 020 US5: Wattlark's mark, which no highlight changes.

use crate::browser_common;

use browser_common::*;
use laravel::testing::prelude::*;

const SKY: &str = "rgb(56, 205, 247)";
const LAUNCHER: &str =
    include_str!("../android/app/src/main/res/drawable/ic_launcher_foreground.xml");

/// AS5-2, AS5-3: sky is picked in the menu, changes the page at once, and is on every page and still
/// there on the sign-in page.
#[laravel::test(app = browser_common::create)]
async fn f011_as5_2_sky_from_the_menu_to_every_page(app: Application) {
    let Some(chrome) = chrome("f011_as5_2_sky").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let status = format!("/shops/{}/status", f.shop);
    tab.sign_in(&status).await;

    let account = button("body", &format!("Account: {OWNER_USERNAME}"));
    tab.click(&account).await;
    tab.click("[...document.querySelectorAll('[role=menuitemradio]')].find(e => e.textContent.trim() === 'Sky')")
        .await;
    tab.must(format!("{HIGHLIGHT} === {SKY:?}"), "not sky at once")
        .await;

    for path in owner_pages(&app, &f).await {
        tab.open(&path).await;
        assert_eq!(tab.js(HIGHLIGHT).await, SKY, "{path}");
    }

    tab.open(&status).await;
    tab.click(&account).await;
    tab.click("[...document.querySelectorAll('[role=menuitem]')].find(e => e.textContent.trim() === 'Log out')")
        .await;
    tab.must("location.pathname === '/login'", "not logged out")
        .await;
    tab.open("/login").await;
    assert_eq!(tab.js(HIGHLIGHT).await, SKY, "sign-in page");
    chrome.close().await;
}

/// 020 AS5-1, AS5-2, FR-025: the mark is black on white in the side panel and on the sign-in page in
/// every highlight, and the browser tab has a picture of it.
#[laravel::test(app = browser_common::create)]
async fn f020_as5_1_the_mark_is_black_on_white_in_every_highlight(app: Application) {
    let Some(chrome) = chrome("f020_as5_1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let mark = "[...document.querySelectorAll('svg[viewBox=\"0 0 64 64\"]')]
        .filter(e => e.checkVisibility())
        .map(e => [getComputedStyle(e.parentElement).backgroundColor, getComputedStyle(e).fill])";
    let black_on_white = json!([["rgb(255, 255, 255)", "rgb(17, 17, 17)"]]);
    let in_every_highlight = async |path: &str| {
        for accent in ["green", "amber", "sky"] {
            tab.js(format!("document.cookie = 'accent={accent}; path=/'"))
                .await;
            tab.open(path).await;
            let shown = tab.js("document.documentElement.dataset.accent").await;
            assert_eq!(shown, accent, "{path}");
            assert_eq!(tab.js(mark).await, black_on_white, "{path} in {accent}");
        }
    };

    tab.open("/login").await;
    in_every_highlight("/login").await;
    let pictures =
        "Promise.all([...document.querySelectorAll('link[rel=icon]')].map(async link => {
        const picture = new Image();
        picture.src = link.href;
        await picture.decode();
        return [new URL(link.href).pathname, picture.naturalWidth > 0];
    }))";
    let want = json!([["/favicon.ico", true], ["/favicon.svg", true]]);
    assert_eq!(tab.js(pictures).await, want);

    let status = format!("/shops/{}/status", f.shop);
    tab.sign_in(&status).await;
    in_every_highlight(&status).await;
    chrome.close().await;
}

/// 020 AS5-3: a device cuts its app icons to a shape of its own, but never inside the circle of 66
/// of the 108 units, so the whole mark is in it.
#[laravel::test(app = browser_common::create)]
async fn f020_as5_3_no_device_cuts_into_the_apps_icon(app: Application) {
    let Some(chrome) = chrome("f020_as5_3").await else {
        return;
    };
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open("/login").await;
    let farthest = format!(
        "(() => {{
            const icon = new DOMParser().parseFromString({}, 'text/xml');
            const of = (e, name) => e.getAttribute('android:' + name);
            return [...icon.querySelectorAll('path')].map(drawn => {{
                const group = drawn.parentElement;
                const line = document.createElementNS('http://www.w3.org/2000/svg', 'path');
                line.setAttribute('d', of(drawn, 'pathData'));
                const at = axis => p => p * of(group, 'scale' + axis) + +of(group, 'translate' + axis) - 54;
                const [x, y] = [at('X'), at('Y')];
                const steps = Array.from({{ length: 1001 }}, (_, i) => (line.getTotalLength() * i) / 1000);
                return Math.max(...steps.map(s => line.getPointAtLength(s)).map(p => Math.hypot(x(p.x), y(p.y))));
            }});
        }})()",
        json!(LAUNCHER)
    );
    let farthest = tab.js(farthest).await;
    let farthest: Vec<f64> = serde_json::from_value(farthest).expect("a distance for each path");
    assert_eq!(farthest.len(), 2);
    assert!(
        farthest.iter().all(|d| (20.0..33.0).contains(d)),
        "{farthest:?}"
    );
    chrome.close().await;
}
