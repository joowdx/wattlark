//! The photos of a sale in a real browser (021 US5): the owner opens one large and closes it from
//! the keyboard alone, and at 360 px too the page fits and passes axe.

mod browser_common;
mod f021_common;

use app::models::Sale;
use browser_common::*;
use f021_common::f018::f014::f010::PHONE_TOKEN;
use f021_common::photos::light_photo;
use f021_common::shoes::{deliver, sold};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test(app = browser_common::create)]
async fn f021_as5_1_a_photo_opens_large_and_closes_from_the_keyboard(app: Application) {
    let test = "f021_as5_1_a_photo_opens_large_and_closes_from_the_keyboard";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let _disk = storage::fake("service-photos").unwrap();
    let picture = light_photo(400, 300);
    let (_, photos) = sold(&app, &[&[&picture]]).await;
    let sent = deliver(&app, PHONE_TOKEN, 2, &picture).await;
    sent.assert_status(201);
    let sale = Sale::find_or_fail(photos[0].sale_id).await.unwrap();
    let page = format!("/shifts/{}", sale.shift_id.unwrap());

    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&page).await;
    let axe = axe_source();
    let small = button("main", "Open photo 1 of 1, Shoe cleaning");
    let large = format!("document.querySelector('{OVERLAY} img')");
    for width in [PHONE.0, 1280] {
        tab.resize(width, PHONE.1).await;
        tab.open(&page).await;
        tab.tab_to(&small).await;
        tab.must(
            format!("{small}.querySelector('img').naturalWidth > 0"),
            "no small photo",
        )
        .await;
        tab.fits(&page, width).await;
        tab.axe_clean(&page, &axe).await;

        tab.enter().await;
        tab.must(format!("{large}?.naturalWidth === 400"), "no large photo")
            .await;
        tab.still().await;
        let says = format!("document.querySelector('{OVERLAY} [role=status]').textContent");
        assert_eq!(tab.js(says).await, "The photo taken for this sale");
        tab.fits(&page, width).await;
        tab.axe_clean(&page, &axe).await;

        tab.escape().await;
        tab.form_closed().await;
        tab.must(
            format!("document.activeElement === {small}"),
            "the focus is lost",
        )
        .await;
    }
    assert_eq!(tab.failed_loads().await, json!([]));
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
