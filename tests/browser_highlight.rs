//! 011 US5 in a real browser: sky, the third highlight. Green and amber are in `browser_look` and
//! `browser_a11y`.

mod browser_common;

use browser_common::*;
use laravel::testing::prelude::*;

const SKY: &str = "rgb(56, 205, 247)";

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
