//! The browser counter in a real browser (003 SC-005, SC-008, FR-019): a double tap records one
//! sale, a sale and a close run with no request leaving the app's own origin, and the counter at
//! 360 px passes axe and takes a sale from the keyboard alone. A code to scan is there at once (015). Since 010 FR-023 only the owner
//! uses it; attendants use the app.

mod browser_common;
mod f003_common;
mod f015_common;
mod f015_owner;
#[path = "f021_common/photos.rs"]
mod photos;

use app::models::{Asks, CatalogueItem, ItemKind};
use browser_common::*;
use f003_common::{Pos, open_shift, pos};
use f015_common::{BPI, example};
use f015_owner::{add_code, answer, current};
use image::ImageFormat;
use photos::{camera_photo, corners, file};
use std::time::Duration;

use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

const SALES: &str = "SELECT count(*) FROM sales";
const OPEN_SHIFTS: &str = "SELECT count(*) FROM shifts WHERE closed_ms IS NULL";

/// Signs the owner in through the sign-in page and opens the counter.
async fn sign_in_at_the_counter(tab: &Tab, p: &Pos) {
    tab.sign_in_as_factory_owner(&p.counter()).await;
    tab.must(
        "document.querySelector('form[aria-label=\"New sale\"]') !== null",
        "not at the counter",
    )
    .await;
}

fn record_sale() -> String {
    button("form[aria-label=\"New sale\"]", "Record sale")
}

/// The first item for sale, a card to tap.
fn first_item() -> String {
    q("form[aria-label=\"New sale\"] [aria-label=Items] button")
}

#[laravel::test(app = browser_common::create)]
async fn f003_sc005_double_tap_records_one_sale(app: Application) {
    let Some(chrome) = chrome("f003_sc005_double_tap_records_one_sale").await else {
        return;
    };
    let p = pos().await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;
    tab.hold_writes(700).await;

    tab.click(&first_item()).await;
    tab.double_click(&record_sale()).await;
    assert_eq!(eventually(SALES, 1).await, 1);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let writes = tab.js("window.__writes").await;
    let posts = writes
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w.as_str().is_some_and(|w| w.ends_with("/sales")))
        .count();
    assert_eq!(posts, 1, "sale sent {posts} times: {writes}");
    assert_eq!(eventually(SALES, 1).await, 1);
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f003_sc008_the_counter_works_without_the_internet(app: Application) {
    let Some(chrome) = chrome("f003_sc008_the_counter_works_without_the_internet").await else {
        return;
    };
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;

    tab.click(&first_item()).await;
    tab.click(&record_sale()).await;
    assert_eq!(eventually(SALES, 1).await, 1);
    assert_eq!(tab.foreign_loads().await, json!([]), "left the shop LAN");

    let page = format!("/shifts/{}", shift.id);
    tab.open(&page).await;
    tab.must(
        "document.getElementById('shift-counted') !== null",
        "not on the open shift",
    )
    .await;
    tab.fill("#shift-counted", "560").await;
    tab.click(&button("main", "Close shift")).await;
    tab.must(
        "document.querySelector('[role=alertdialog]') !== null",
        "no confirm",
    )
    .await;
    // Headless Chrome delivers no synthetic input to this page once the confirm is up, so the
    // confirm is clicked from the page itself.
    tab.js(format!(
        "{}.click()",
        button("[role=alertdialog]", "Close shift")
    ))
    .await;
    tab.must(
        "document.getElementById('shift-counted') === null",
        "the shift did not close",
    )
    .await;
    assert_eq!(eventually(OPEN_SHIFTS, 0).await, 0);
    assert_eq!(tab.foreign_loads().await, json!([]), "left the shop LAN");
    assert_eq!(tab.failed_loads().await, json!([]), "files failed to load");
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// FR-019: no serious axe finding at 360 px, with no shift open and with one, and a sale of two rung
/// up with the keyboard alone.
#[laravel::test(app = browser_common::create)]
async fn f003_fr019_the_counter_at_360_px_by_keyboard(app: Application) {
    let Some(chrome) = chrome("f003_fr019_the_counter_at_360_px_by_keyboard").await else {
        return;
    };
    let axe = axe_source();
    let p = pos().await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;
    let counter = p.counter();
    tab.fits(&counter, PHONE.0).await;
    tab.axe_clean(&counter, &axe).await;

    open_shift(&app, &p.ana, &p).await;
    tab.open(&counter).await;
    tab.must(
        "document.body.textContent.includes(\"Goes into ana's open shift.\")",
        "the open shift is not shown",
    )
    .await;
    tab.fits(&counter, PHONE.0).await;
    tab.axe_clean(&counter, &axe).await;

    tab.tab_to(&first_item()).await;
    tab.enter().await;
    tab.fits(&counter, PHONE.0).await;
    tab.axe_clean(&counter, &axe).await;
    tab.tab_to(&button("form[aria-label=\"New sale\"]", "One more"))
        .await;
    tab.enter().await;
    tab.must(
        "document.querySelector('form[aria-label=\"New sale\"] input[inputmode=numeric], form[aria-label=\"New sale\"] input[id$=-quantity]')?.value === '2'",
        "quantity not raised",
    )
    .await;
    tab.tab_to(&record_sale()).await;
    tab.enter().await;
    assert_eq!(eventually(SALES, 1).await, 1);
    let quantity = "SELECT sum(quantity) FROM sale_lines";
    assert_eq!(eventually(quantity, 2).await, 2);
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// 014 US1: a wash sold with the name of a customer whose order is in the queue; the number to write
/// on the bag comes up by itself, and the next sale can start from the keyboard after it.
#[laravel::test(app = browser_common::create)]
async fn f014_as1_2_the_number_for_the_bag_comes_up_after_the_sale(app: Application) {
    let Some(chrome) = chrome("f014_as1_2_the_number_for_the_bag_comes_up_after_the_sale").await
    else {
        return;
    };
    let axe = axe_source();
    let p = pos().await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;
    let counter = p.counter();
    let sheet = "[role=dialog]";
    let leave = button(sheet, "Leave it waiting");
    let sell = async |number: i64| {
        tab.click(&record_sale()).await;
        let shown = format!(
            "document.querySelector('{sheet}')?.textContent.includes('Write {number} on the bag.')"
        );
        tab.must(&shown, "the number is not shown").await;
    };

    tab.click(&first_item()).await;
    tab.fill("#name-on-bag", "Mrs. Reyes").await;
    sell(1).await;
    tab.fits(&counter, PHONE.0).await;
    tab.axe_clean(&counter, &axe).await;
    tab.tab_to(&leave).await;
    tab.enter().await;
    tab.must(
        "document.querySelector('[role=dialog]') === null
         && document.querySelector('form[aria-label=\"New sale\"]').contains(document.activeElement)",
        "the focus did not go back to the sale",
    )
    .await;

    tab.click(&first_item()).await;
    tab.fill("#name-on-bag", "rey").await;
    tab.fits(&counter, PHONE.0).await;
    tab.axe_clean(&counter, &axe).await;
    tab.click(&button("[aria-label=\"Names in the queue\"]", "Mrs. Reyes"))
        .await;
    sell(2).await;
    let named = "SELECT count(*) FROM sale_names WHERE name = 'Mrs. Reyes'";
    assert_eq!(eventually(named, 2).await, 2);
    chrome.close().await;
}

/// 014 AS8-1 and AS8-5: a wash sold to be paid later is in the queue as not paid; when it is ready
/// the money is taken first, and the clothes are given in the same save.
#[laravel::test(app = browser_common::create)]
async fn f014_as8_5_sold_to_be_paid_later_then_paid_and_released(app: Application) {
    let Some(chrome) = chrome("f014_as8_5_sold_to_be_paid_later_then_paid_and_released").await
    else {
        return;
    };
    let p = pos().await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;
    let sheet = "[role=dialog]";
    let shows = async |text: &str| {
        let shown = format!("document.querySelector('{sheet}')?.textContent.includes('{text}')");
        tab.must(&shown, &format!("{text} is not shown")).await;
    };

    tab.click(&first_item()).await;
    tab.click(&button("[aria-label=Payment]", "Pay later"))
        .await;
    tab.click(&button("form[aria-label=\"New sale\"]", "Record, not paid"))
        .await;
    shows("Not paid ₱60.00").await;
    assert_eq!(tab.foreign_loads().await, json!([]), "left the shop LAN");

    tab.open(&p.path("/queue")).await;
    let in_stage = async |stage: &str| {
        let row = "document.querySelector('[data-order=\"1\"]')?.textContent";
        tab.must(format!("{row}.includes('{stage}')"), "not there yet")
            .await;
        tab.open_form(&q("[data-order=\"1\"]"), "Order 1").await;
    };
    in_stage("to wash").await;
    tab.click(&button(sheet, "Put in a washer")).await;
    tab.click(&q(&format!("{sheet} [data-machine=\"Washer 1\"]")))
        .await;
    in_stage("washing").await;
    tab.click(&button(sheet, "Packed")).await;
    in_stage("ready").await;
    tab.click(&button(sheet, "Take payment")).await;
    tab.click(&button(sheet, "Take ₱60.00 and release")).await;

    let given = "SELECT count(*) FROM queue_entries WHERE step = 'released' AND reason IS NULL";
    assert_eq!(eventually(given, 1).await, 1);
    let paid = "SELECT sum(amount_minor) FROM later_payments";
    assert_eq!(eventually(paid, 6_000).await, 6_000);
    tab.open(&p.path("/unpaid")).await;
    tab.must(
        "document.body.textContent.includes('Every order is paid.')",
        "the order is still owed",
    )
    .await;
    chrome.close().await;
}

/// AS2-9 and research R9: the code with the total in it is there in under a second, at least 280 px
/// wide on a phone, and the sale names the method and the number typed.
#[laravel::test(app = browser_common::create)]
async fn f015_sc006_the_code_is_there_in_under_a_second(app: Application) {
    let Some(chrome) = chrome("f015_sc006_the_code_is_there_in_under_a_second").await else {
        return;
    };
    let axe = axe_source();
    let p = pos().await;
    let bpi = add_code(&app, &p, "BPI", &example(BPI).content).await;
    answer(&app, &p, &bpi, true).await;
    let server = serve(&app).await;
    let form = "form[aria-label=\"New sale\"]";
    let shown = "(e => e !== null && e.complete && e.naturalWidth > 0
        && e.getBoundingClientRect().width >= 280)(document.querySelector('form img'))";
    let chosen = async |size: (i64, i64)| {
        let tab = chrome.tab(&server, size).await;
        sign_in_at_the_counter(&tab, &p).await;
        tab.click(&first_item()).await;
        tab.click(&button(form, "BPI")).await;
        let took = tab.wait_for(shown, Duration::from_secs(5)).await;
        let took = took.unwrap_or_else(|| panic!("no code of at least 280 px at {size:?}"));
        assert!(
            took < Duration::from_secs(1),
            "the code took {took:?} at {size:?}"
        );
        tab
    };
    // Beside the items the sale's column is at its narrowest.
    chosen((900, 800)).await;
    let tab = chosen(PHONE).await;
    let counter = p.counter();
    tab.fits(&counter, PHONE.0).await;
    tab.axe_clean(&counter, &axe).await;

    tab.fill("#payment-reference", "BPI0001").await;
    tab.click(&record_sale()).await;
    let named = format!(
        "SELECT count(*) FROM sales WHERE payment_ref = 'BPI0001' AND payment_version_id = '{}'",
        current(&p, "BPI").await.id
    );
    assert_eq!(eventually(&named, 1).await, 1);
    assert_eq!(tab.failed_loads().await, json!([]), "files failed to load");
    chrome.close().await;
}

/// The page after its script put `bytes` into the first field for a photo.
async fn choose_photo(tab: &Tab, name: &str, mime: &str, bytes: &[u8]) {
    choose_photo_of(tab, 1, name, mime, bytes).await;
}

/// The same for the single item `piece`, counted from 1.
async fn choose_photo_of(tab: &Tab, piece: usize, name: &str, mime: &str, bytes: &[u8]) {
    let field = format!(
        "document.querySelectorAll('form[aria-label=\"New sale\"] input[type=file]')[{}]",
        piece - 1
    );
    tab.js(format!(
        "(() => {{ const files = new DataTransfer();
           files.items.add(new File([new Uint8Array({})], {name:?}, {{ type: {mime:?} }}));
           {field}.files = files.files;
           {field}.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()",
        json!(bytes)
    ))
    .await;
}

/// 021 US2: the owner sells a service that needs a photo, from a file.
#[laravel::test(app = browser_common::create)]
async fn f021_as2_1_a_sale_with_a_photo_from_a_file(app: Application) {
    let Some(chrome) = chrome("f021_as2_1_a_sale_with_a_photo_from_a_file").await else {
        return;
    };
    let _disk = storage::fake("service-photos").unwrap();
    let axe = axe_source();
    let p = pos().await;
    CatalogueItem::factory()
        .recycle(&p.shop)
        .of(ItemKind::Service)
        .state(|i, _| i.name("Shoe cleaning").asks_photo(Asks::Required))
        .priced(25_000, p.owner.id)
        .create()
        .await
        .unwrap();
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;
    let form = "form[aria-label=\"New sale\"]";
    let reads_well = async |state: &str| {
        for (width, height) in [PHONE, DESKTOP] {
            tab.resize(width, height).await;
            tab.still().await;
            tab.fits(state, width).await;
            tab.axe_clean(&format!("{state} at {width}"), &axe).await;
            assert_eq!(tab.small_targets().await, json!([]), "{state} at {width}");
        }
        tab.resize(PHONE.0, PHONE.1).await;
    };
    let says =
        |text: &str| format!("document.querySelector('main').textContent.includes('{text}')");
    let photos = async |n: usize| {
        let shown = format!(
            "document.querySelectorAll('{form} button[aria-label^=\"Look at photo\"]').length === {n}"
        );
        tab.must(&shown, &format!("not {n} photos")).await;
    };

    let shoes = "[...document.querySelectorAll('[aria-label=Items] button')]
                   .find(b => b.textContent.includes('Shoe cleaning'))";
    tab.click(shoes).await;
    tab.must(says("Shoe cleaning needs a photo"), "it asks for nothing")
        .await;
    tab.must(
        format!("{}.disabled", record_sale()),
        "it can be recorded without a photo",
    )
    .await;
    reads_well("asked").await;

    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"></svg>"#;
    choose_photo(&tab, "shoes.svg", "image/svg+xml", svg).await;
    tab.must(says("Choose a photo. An SVG is a drawing."), "not refused")
        .await;
    photos(0).await;
    reads_well("refused").await;

    let large = camera_photo(&corners(2000, 1500), 6);
    choose_photo(&tab, "shoes.jpg", "image/jpeg", &large).await;
    photos(1).await;
    let png = file(corners(300, 200), ImageFormat::Png);
    choose_photo(&tab, "sole.png", "image/png", &png).await;
    photos(2).await;
    reads_well("with photos").await;

    tab.click(&record_sale()).await;
    assert_eq!(eventually(SALES, 1).await, 1);
    let kept = "SELECT count(*) FROM service_photo_files WHERE bytes <= 307200";
    assert_eq!(eventually(kept, 2).await, 2);
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// 021 US2: three of one service, each with its own photos, and one without.
#[laravel::test(app = browser_common::create)]
async fn f021_as2_13_three_items_with_their_own_photos_and_one_skipped(app: Application) {
    let Some(chrome) =
        chrome("f021_as2_13_three_items_with_their_own_photos_and_one_skipped").await
    else {
        return;
    };
    let _disk = storage::fake("service-photos").unwrap();
    let axe = axe_source();
    let p = pos().await;
    CatalogueItem::factory()
        .recycle(&p.shop)
        .of(ItemKind::Service)
        .state(|i, _| i.name("Helmet cleaning").asks_photo(Asks::Required))
        .priced(8_000, p.owner.id)
        .create()
        .await
        .unwrap();
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    sign_in_at_the_counter(&tab, &p).await;
    let helmet = "[...document.querySelectorAll('[aria-label=Items] button')]
                    .find(b => b.textContent.includes('Helmet cleaning'))";
    let photos = async |piece: usize, n: usize| {
        let shown = format!(
            "document.querySelectorAll('button[aria-label^=\"Look at photo\"][aria-label*=\"Helmet cleaning {piece}\"]').length === {n}"
        );
        tab.must(&shown, &format!("not {n} photos of {piece}"))
            .await;
    };
    let says =
        |text: &str| format!("document.querySelector('main').textContent.includes('{text}')");

    for _ in 0..3 {
        tab.click(helmet).await;
    }
    let row = |i: u32| file(corners(300 + i, 200), ImageFormat::Png);
    choose_photo_of(&tab, 1, "front.png", "image/png", &row(1)).await;
    photos(1, 1).await;
    choose_photo_of(&tab, 1, "back.png", "image/png", &row(2)).await;
    photos(1, 2).await;
    choose_photo_of(&tab, 3, "third.png", "image/png", &row(3)).await;
    photos(3, 1).await;
    tab.must(
        says("Helmet cleaning 2 needs a photo"),
        "the second is not asked for",
    )
    .await;
    let skip = "document.querySelector('button[aria-label=\"Skip photo of Helmet cleaning 2\"]')";
    tab.click(skip).await;
    tab.must(says("Photo skipped"), "it is not skipped").await;
    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        tab.still().await;
        tab.fits("three items", width).await;
        tab.axe_clean(&format!("three items at {width}"), &axe)
            .await;
        assert_eq!(tab.small_targets().await, json!([]), "at {width}");
    }
    tab.resize(PHONE.0, PHONE.1).await;

    tab.click(&record_sale()).await;
    assert_eq!(eventually(SALES, 1).await, 1);
    let first = "SELECT count(*) FROM service_photos WHERE piece = 1";
    assert_eq!(eventually(first, 2).await, 2);
    let all = "SELECT count(*) FROM service_photos p JOIN sale_lines l ON l.id = p.sale_line_id
               WHERE p.piece IN (1, 3) AND l.quantity = 3";
    assert_eq!(eventually(all, 3).await, 3);
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
