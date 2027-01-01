//! The page Payments in a real browser (026 US1, US2, US7): older ones come by themselves, Back
//! finds the same row, and a sheet that steps through them.

use crate::browser_common;
use crate::f026_common;

use app::actions::sale_payments::NewPayment;
use browser_common::*;
use f026_common::Paid;
use f026_common::f014::money::by_reference;
use f026_common::f014::{Floor, floor};
use f026_common::page::sold;
use f026_common::receipts::photographed;
use laravel::testing::prelude::*;

const ROWS: &str = "document.querySelectorAll('[id^=payment-0]').length";
const TO_THE_END: &str =
    "(m => m.scrollTo({ top: m.scrollHeight }))(document.querySelector('main'))";
/// The row nearest to the top of the list on the screen.
const TOP_ROW: &str = "(() => {
    const top = document.querySelector('main').getBoundingClientRect().top + 200;
    return [...document.querySelectorAll('[id^=payment-0]')]
        .find(e => e.getBoundingClientRect().top >= top)?.id ?? null; })()";
const SHEET: &str = "[role=dialog]";

/// Pays `n` sales by GCash, whose numbers end in 001, 002 and so on.
async fn paid(f: &Floor<'_>, n: usize) {
    for no in 1..=n {
        let payment = by_reference(f.p.gcash.id, &format!("GCASH{no:03}"));
        sold(f, &f.p.owner, None, 1, payment).await;
    }
}

fn says(text: &str) -> String {
    format!("document.body.innerText.includes({text:?})")
}

/// Scrolls down until the list has `rows`.
async fn scrolled_to(tab: &Tab, rows: usize) {
    tab.must(format!("{TO_THE_END}, {ROWS} >= {rows}"), "no older ones")
        .await;
}

async fn sheet_says(tab: &Tab, text: &str) {
    let sheet = q(SHEET);
    let there = format!("{sheet}?.innerText.includes({text:?})");
    tab.must(there, &format!("the sheet does not say {text}"))
        .await;
}

/// Headless Chrome gives no real key to a dialog.
async fn key(tab: &Tab, key: &str) {
    tab.js(format!(
        "document.activeElement.dispatchEvent(
            new KeyboardEvent('keydown', {{ key: {key:?}, bubbles: true }}))"
    ))
    .await;
}

#[laravel::test(app = browser_common::create)]
async fn f026_as1_11_older_ones_come_by_themselves_until_the_end(app: Application) {
    let Some(chrome) = chrome("f026_as1_11").await else {
        return;
    };
    let f = floor(&app).await;
    paid(&f, 120).await;
    let page = f.p.path("/payments/taken");
    let mut server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&page).await;
    tab.must(format!("{ROWS} >= 50"), "no payments").await;
    assert_eq!(tab.js(says("No older payments")).await, false);
    scrolled_to(&tab, 100).await;

    server.cut();
    tab.must(
        format!(
            "{TO_THE_END}, {}",
            says("Older payments could not be loaded.")
        ),
        "the failure is not said",
    )
    .await;
    assert_eq!(tab.js(ROWS).await, 100, "what was there stays");
    server.resume().await;
    tab.click(&button("main", "Try again")).await;
    tab.must(format!("{ROWS} === 120"), "not the rest").await;
    tab.must(says("No older payments in these days."), "no end")
        .await;
    tab.fits(&page, PHONE.0).await;
    assert_eq!(tab.js("location.search").await, "");
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

/// Waits for the other page, goes back to `page`, and finds `seen` where it was.
async fn back_to(tab: &Tab, page: &str, seen: &serde_json::Value) {
    tab.must(format!("location.pathname !== {page:?}"), "not gone")
        .await;
    tab.js("history.back()").await;
    tab.must(
        format!("{TOP_ROW} === {seen}"),
        "another row than before is at the top",
    )
    .await;
}

#[laravel::test(app = browser_common::create)]
async fn f026_as1_12_back_finds_the_same_row(app: Application) {
    let Some(chrome) = chrome("f026_as1_12").await else {
        return;
    };
    let f = floor(&app).await;
    paid(&f, 120).await;
    let page = f.p.path("/payments/taken");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in_as_factory_owner(&page).await;
    scrolled_to(&tab, 100).await;
    let main = q("main");
    tab.js(format!(
        "{main}.scrollTo({{ top: {main}.scrollTop - 700 }})"
    ))
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    let seen = tab.js(TOP_ROW).await;
    assert!(seen.is_string());
    let shifts = f.p.path("/shifts");
    tab.click(&format!("document.querySelector('a[href=\"{shifts}\"]')"))
        .await;
    back_to(&tab, &page, &seen).await;

    // By way of a sale, opened from its payment.
    tab.js(format!("document.getElementById({seen}).click()"))
        .await;
    let sale = "document.querySelector('[role=dialog] a[href*=\"/orders/\"]')";
    tab.click(sale).await;
    back_to(&tab, &page, &seen).await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f026_as2_2_next_goes_on_past_the_last_loaded(app: Application) {
    let Some(chrome) = chrome("f026_as2_2").await else {
        return;
    };
    let f = floor(&app).await;
    paid(&f, 55).await;
    let page = f.p.path("/payments/taken");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in_as_factory_owner(&page).await;
    tab.must(format!("{ROWS} >= 50"), "no payments").await;
    let first = "document.querySelector('[id^=payment-0]')";
    let opener = tab.js(format!("{first}.id")).await;
    tab.click(first).await;
    sheet_says(&tab, "GCASH055").await;
    sheet_says(&tab, "1 of 55").await;
    tab.click(&button(SHEET, "Next")).await;
    sheet_says(&tab, "GCASH054").await;
    let new = by_reference(f.p.gcash.id, "GCASH999");
    sold(&f, &f.p.owner, None, 1, new).await;
    key(&tab, "ArrowLeft").await;
    sheet_says(&tab, "GCASH055").await;
    let next = button(SHEET, "Next");
    for no in (1..55).rev() {
        tab.click(&next).await;
        sheet_says(&tab, &format!("GCASH{no:03}")).await;
    }
    sheet_says(&tab, "55 of 55").await;
    // The focus is still on the button that has nothing more to show.
    key(&tab, "ArrowLeft").await;
    sheet_says(&tab, "54 of 55").await;
    key(&tab, "Escape").await;
    tab.must(format!("{} === null", q(SHEET)), "still open")
        .await;
    assert!(opener.is_string());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f026_as2_7_an_open_payment_takes_the_whole_small_screen(app: Application) {
    let Some(chrome) = chrome("f026_as2_7").await else {
        return;
    };
    let f = floor(&app).await;
    paid(&f, 2).await;
    let page = f.p.path("/payments/taken");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, (375, 812)).await;
    tab.sign_in_as_factory_owner(&page).await;
    tab.must(format!("{ROWS} === 2"), "no payments").await;
    tab.click("document.querySelector('[id^=payment-0]')").await;
    sheet_says(&tab, "1 of 2").await;
    let whole = format!(
        "(r => r.left === 0 && r.top === 0 && r.width === 375 && r.height === 812)(
            {}.getBoundingClientRect())",
        q(SHEET)
    );
    tab.must(whole, "not the whole screen").await;
    tab.click(&button(SHEET, "Next")).await;
    sheet_says(&tab, "GCASH001").await;
    let tick = format!("{}.querySelector('[role=checkbox]')", q(SHEET));
    tab.click(&tick).await;
    let ticked = "SELECT count(*) FROM received_entries WHERE received = 1";
    assert_eq!(eventually(ticked, 1).await, 1);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f026_sc008_a_payment_has_one_line_on_the_card_of_its_sale(app: Application) {
    let Some(chrome) = chrome("f026_sc008").await else {
        return;
    };
    let axe = axe_source();
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    sold(&f, &f.p.ana, Some(&shift), 1, NewPayment::Cash).await;
    photographed(&f, &shift, "GCASH0012345678", Some(6_000)).await;
    let page = format!("/shifts/{}", shift.id);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in_as_factory_owner(&page).await;
    // The longest it gets: someone else took it, and a mark stands under it.
    for ((width, height), most) in [(DESKTOP, 84.0), ((375, 812), 110.0)] {
        tab.resize(width, height).await;
        tab.must(says("GCASH0012345678"), "no payment").await;
        tab.fits(&page, width).await;
        let lines = "document.querySelectorAll('ul[aria-label=Payments] > li')";
        assert_eq!(tab.js(format!("{lines}.length")).await, 1);
        let tall = tab.js(format!("{lines}[0].getBoundingClientRect().height"));
        let tall = tall.await.as_f64().unwrap();
        assert!(tall <= most, "{tall} px at {width}");
    }
    tab.click(&format!(
        "{}.querySelector('button')",
        q("ul[aria-label=Payments]")
    ))
    .await;
    sheet_says(&tab, "GCASH0012345678").await;
    tab.axe_clean(&page, &axe).await;
    let list = f.p.path("/payments/taken");
    tab.open(&list).await;
    tab.must(format!("{ROWS} === 2"), "no payments").await;
    tab.fits(&list, 375).await;
    tab.axe_clean(&list, &axe).await;
    tab.resize(DESKTOP.0, DESKTOP.1).await;
    tab.fits(&list, DESKTOP.0).await;
    tab.axe_clean(&list, &axe).await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f026_fr010_a_long_mark_stays_in_its_column(app: Application) {
    let Some(chrome) = chrome("f026_fr010").await else {
        return;
    };
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    for number in ["REF000001", "REF000002"] {
        let paid = photographed(&f, &shift, number, None).await;
        Paid::from(&paid).says("204615", Some("2026-12-26")).await;
    }
    let page = f.p.path("/payments/taken");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in_as_factory_owner(&page).await;
    let out = "[...document.querySelectorAll('[data-note]')]
        .filter(e => e.getBoundingClientRect().right > e.closest('td').getBoundingClientRect().right)
        .map(e => e.textContent)";
    for (width, height) in [DESKTOP, (1024, 768), (821, 1100), (375, 812)] {
        tab.resize(width, height).await;
        tab.must(
            says("Same number as another payment, and 1 more"),
            "no mark",
        )
        .await;
        tab.fits(&page, width).await;
        assert_eq!(tab.js(out).await, serde_json::json!([]), "at {width} px");
    }
    chrome.close().await;
}
