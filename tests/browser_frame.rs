//! 011 User Story 3 in a real browser: the pictures move while a machine runs, the side list and
//! the bottom bar stay in place from page to page, and one live connection feeds them all.

use crate::browser_common;

use std::time::Duration;

use browser_common::*;
use chromiumoxide::cdp::browser_protocol::emulation::{MediaFeature, SetEmulatedMediaParams};
use laravel::testing::prelude::*;

const LIST: &str = "document.querySelector('nav[aria-label=\"Your machines\"]')";
const TWO_SECONDS: Duration = Duration::from_secs(2);

/// Whether a picture inside `el` is moving now, as the browser's own animations say.
fn moves(el: &str) -> String {
    format!(
        "document.getAnimations().some(a => a.playState === 'running' && a.effect.target.matches('[data-moves], [data-moves] *') && {el}?.contains(a.effect.target))"
    )
}

async fn open(chrome: &Chrome, server: &Server, f: &Fixture) -> Tab {
    let tab = chrome.tab(server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/status", f.shop)).await;
    let idle = format!(
        "{}?.querySelector('[data-status]')?.textContent === 'Idle'",
        card(f)
    );
    tab.must(idle, "not idle").await;
    tab.js("window.__same_page = 1").await;
    tab
}

/// AS3-5, SC-005: the picture on the card and the one in the side list start and stop with the
/// machine, without a reload.
#[laravel::test(app = browser_common::create)]
async fn f011_sc005_a_picture_starts_and_stops_within_2s(app: Application) {
    let Some(chrome) = chrome("f011_sc005").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open(&chrome, &server, &f).await;
    let both = format!("{} && {}", moves(&card(&f)), moves(LIST));
    let neither = format!("!({}) && !({})", moves(&card(&f)), moves(LIST));
    tab.must(&neither, "an idle machine's picture moves").await;

    let started = t.now();
    start_run(&t, f.run(), started).await;
    let took = tab.wait_for(&both, TWO_SECONDS).await;
    assert!(
        took.is_some(),
        "not moving within 2 s: {}",
        text(&tab, &f).await
    );

    finish_run(&t, &f, started).await;
    let took = tab.wait_for(&neither, TWO_SECONDS).await;
    assert!(
        took.is_some(),
        "still moving after 2 s: {}",
        text(&tab, &f).await
    );
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// AS3-6: with reduced motion nothing on the page moves, and the word still says Running.
#[laravel::test(app = browser_common::create)]
async fn f011_as3_6_nothing_moves_with_reduced_motion(app: Application) {
    let Some(chrome) = chrome("f011_as3_6").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open(&chrome, &server, &f).await;
    let reduce = SetEmulatedMediaParams::builder()
        .feature(MediaFeature::new("prefers-reduced-motion", "reduce"))
        .build();
    tab.page.execute(reduce).await.expect("reduced motion");

    start_run(&t, f.run(), t.now()).await;
    let word = format!(
        "{}.querySelector('[data-status]')?.textContent === 'Running' && {LIST}.textContent.includes('Running')",
        card(&f)
    );
    tab.must(word, "no word says it runs").await;
    let moving = "document.getAnimations().filter(a => a.playState === 'running').length";
    assert_eq!(tab.js(moving).await, 0);
    chrome.close().await;
}

/// AS3-7: the side list opens a machine from any page. The frame is kept meanwhile: the list
/// does not jump back to its top, and the one live connection stays open and still feeds it.
#[laravel::test(app = browser_common::create)]
async fn f011_as3_7_the_side_list_opens_a_machine_and_stays_as_it_was(app: Application) {
    let Some(chrome) = chrome("f011_as3_7").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    for i in 1..=20 {
        t.create_machine(f.shop, &format!("Bare {i:02}")).await;
    }
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open(&chrome, &server, &f).await;
    tab.js(
        "window.__opened = 0; window.EventSource = class extends window.EventSource {
            constructor(...a) { super(...a); window.__opened += 1; } }",
    )
    .await;
    tab.js(format!("{LIST}.scrollTop = 200")).await;

    tab.click("[...document.querySelectorAll('nav[aria-label=Main] a')].find(a => a.textContent.includes('Events'))")
        .await;
    tab.must("location.pathname.endsWith('/events')", "not on Events")
        .await;
    assert_eq!(tab.js(format!("{LIST}.scrollTop")).await, 200);

    let link = format!("{LIST}.querySelector('a[href*=\"{}\"]')", f.machine);
    tab.click(&link).await;
    let there = format!(
        "location.pathname === '/shops/{}/machines/{}/readings' && document.querySelector('main h1')?.textContent === 'Washer 1'",
        f.shop, f.machine
    );
    tab.must(there, "the machine's page did not open").await;
    assert_eq!(tab.js("window.__opened").await, 0, "a second connection");

    f.meter.set(|p| p.power_w = 777.0);
    tab.must(
        format!("{link}.textContent.includes('777 W')"),
        "the list no longer follows the meter",
    )
    .await;
    assert_eq!(tab.js("window.__same_page").await, 1, "the page reloaded");
    chrome.close().await;
}

/// The three widths have one markup: names in the side list for a screen reader even where only
/// pictures fit, and the sections at the bottom of a phone with no side list.
#[laravel::test(app = browser_common::create)]
async fn f011_as3_7_the_side_list_at_each_width(app: Application) {
    let Some(chrome) = chrome("f011_as3_7_widths").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let _clock = pump(&t.clock);
    let server = serve(&app).await;
    let tab = open(&chrome, &server, &f).await;
    let width = format!("Math.round({LIST}.closest('aside').getBoundingClientRect().width)");
    let sections = "document.querySelector('nav[aria-label=Main]').getBoundingClientRect()";

    assert_eq!(tab.js(&width).await, 288);
    tab.resize(1000, 800).await;
    tab.must(format!("{width} === 76"), "not the narrow panel")
        .await;
    assert_eq!(
        tab.js(format!(
            "{LIST}.querySelector('a').innerText.includes('Washer 1')"
        ))
        .await,
        true,
        "the narrow list lost its names"
    );
    tab.fits("status", 1000).await;

    tab.resize(PHONE.0, PHONE.1).await;
    tab.must(format!("{width} === 0"), "a side list on a phone")
        .await;
    assert_eq!(
        tab.js(format!(
            "Math.round({sections}.bottom) === innerHeight && {sections}.width === innerWidth"
        ))
        .await,
        true,
        "the sections are not at the bottom"
    );
    tab.fits("status", PHONE.0).await;
    chrome.close().await;
}
