//! Payment codes in a real browser (015 US1, US3): from a picture to a method that shows its code,
//! and the code with ₱1.00 in it that the owner tries. And a method added by mistake, deleted (US9).

mod browser_common;
mod f015_common;

use browser_common::*;
use f015_common::{BPI, example, png};
use laravel::testing::prelude::*;
use serde_json::json;

const CODES: &str = "SELECT count(*) FROM payment_codes";
const CURRENT: &str = "SELECT count(*) FROM payment_method_versions WHERE superseded_ms IS NULL";
const ANSWERS: &str = "SELECT count(*) FROM payment_method_versions WHERE takes_amount = 1";

/// Gives the page's file field a picture, as the browser's own file window would.
async fn give_picture(tab: &Tab, png: &[u8]) {
    let file = q("input[type=file]");
    tab.must(format!("{file} !== null"), "no field for the picture")
        .await;
    tab.js(format!(
        "(() => {{ const bytes = new Uint8Array({});
           const files = new DataTransfer();
           files.items.add(new File([bytes], 'code.png', {{ type: 'image/png' }}));
           {file}.files = files.files; }})()",
        json!(png)
    ))
    .await;
}

/// A picture on the page, wholly loaded and at least 280 px wide (015 SC-003).
fn code_shown(alt: &str) -> String {
    format!(
        "(e => e !== null && e.complete && e.naturalWidth > 0
            && e.getBoundingClientRect().width >= 280)(document.querySelector('img[alt=\"{alt}\"]'))"
    )
}

#[laravel::test(app = browser_common::create)]
async fn f015_us1_from_a_picture_to_a_tried_method(app: Application) {
    let Some(chrome) = chrome("f015_us1_from_a_picture_to_a_tried_method").await else {
        return;
    };
    let axe = axe_source();
    let shop = Api::with_owner(&app).await.create_shop("Main").await;
    let page = format!("/shops/{shop}/payment-methods");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&page).await;

    tab.open_form(&button("main", "From a QR code"), "Add payment method")
        .await;
    give_picture(&tab, &png(&example(BPI).content)).await;
    tab.fits(&page, PHONE.0).await;
    tab.axe_clean(&page, &axe).await;
    tab.click(&button(OVERLAY, "Read the code")).await;
    tab.must(
        "document.body.textContent.includes('do not prove that the account is yours')",
        "the details are not shown",
    )
    .await;
    assert_eq!(eventually(CODES, 0).await, 0, "added before the owner said");
    tab.fits(&page, PHONE.0).await;
    tab.axe_clean(&page, &axe).await;

    tab.fill("#new-code-name", "BPI Laundry").await;
    tab.click(&button(OVERLAY, "Add")).await;
    tab.must(code_shown("Code for ₱1.00, BPI Laundry"), "no code to try")
        .await;
    tab.fits(&page, PHONE.0).await;
    tab.axe_clean(&page, &axe).await;
    tab.click(&button("[role=dialog]", "Yes, it shows ₱1.00"))
        .await;
    assert_eq!(eventually(ANSWERS, 1).await, 1);
    tab.must(
        "document.querySelector('main').textContent.includes('Amount is in the code · Tried ')",
        "the answer is not in the list",
    )
    .await;
    assert_eq!(tab.foreign_loads().await, json!([]), "left the shop LAN");
    assert_eq!(tab.failed_loads().await, json!([]), "files failed to load");
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f015_as9_2_an_unused_method_is_deleted_from_the_page(app: Application) {
    let Some(chrome) = chrome("f015_as9_2_an_unused_method_is_deleted_from_the_page").await else {
        return;
    };
    let shop = Api::with_owner(&app).await.create_shop("Main").await;
    let page = format!("/shops/{shop}/payment-methods");
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in(&page).await;
    tab.open_form(&button("main", "Name and number"), "Add payment method")
        .await;
    tab.fill("#method-name", "Gcahs").await;
    tab.fill("#method-number", "0917 555 0123").await;
    tab.click(&button(OVERLAY, "Add")).await;
    tab.form_closed().await;

    tab.click(&button("main", "Delete")).await;
    tab.asks("Delete Gcahs?").await;
    tab.answer("Cancel").await;
    assert_eq!(eventually(CURRENT, 0).await, 1, "deleted after Cancel");

    tab.click(&button("main", "Delete")).await;
    tab.asks("Delete Gcahs?").await;
    tab.answer("Delete").await;
    tab.must(
        "document.body.textContent.includes('Gcahs deleted.')",
        "it does not say that it is deleted",
    )
    .await;
    tab.must(
        "![...document.querySelectorAll('main li')].some(li => li.textContent.includes('Gcahs'))",
        "still in the list",
    )
    .await;
    assert_eq!(eventually(CURRENT, 0).await, 0);
    chrome.close().await;
}
