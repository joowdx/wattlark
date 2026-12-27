//! The photos of a sale in a real browser (021 US5): the owner opens one large and closes it from
//! the keyboard alone, and at 360 px too the page fits and passes axe. In the queue they replace one
//! until the work starts (US4), and the old picture stays with the
//! change (US5).

use crate::browser_common;
use crate::f021_common;

use app::models::{PhotoChange, Sale, ServicePhotoChange};
use browser_common::*;
use f021_common::f018::f014::f010::PHONE_TOKEN;
use f021_common::f018::f014::{MINUTE, key, outcomes};
use f021_common::f018::line;
use f021_common::photos::light_photo;
use f021_common::shoes::{deliver, shoes, sold};
use f021_common::{asking, fingerprint, with_photos};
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

/// 021 US4: the owner replaces a photo in the queue until the work starts.
#[laravel::test(app = browser_common::create)]
async fn f021_as4_13_a_photo_is_replaced_in_the_queue_until_the_start(app: Application) {
    let test = "f021_as4_13_a_photo_is_replaced_in_the_queue_until_the_start";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let _disk = storage::fake("service-photos").unwrap();
    let old = light_photo(400, 300);
    let f = shoes(&app).await;
    let cleaning = asking(line(&f.sells.shoes, 2, 25_000, &[]), "required", "no", true);
    let mut sale = f.sale(2, &[with_photos(cleaning, &[(&old, 1_000)])], None);
    sale["data"]["order_number"] = json!(1);
    sale["data"]["lines"][0]["no_photo"] = json!("camera");
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let sent = deliver(&app, PHONE_TOKEN, 2, &old).await;
    sent.assert_status(201);

    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let page = format!("{}?in={}", f.kit.pos.path("/queue"), f.kit.pos.shop.id);
    tab.sign_in_as_factory_owner(&page).await;
    let axe = axe_source();
    let reads_well = async |state: &str| {
        for (width, height) in [DESKTOP, PHONE] {
            tab.resize(width, height).await;
            tab.still().await;
            tab.fits(state, width).await;
            tab.axe_clean(state, &axe).await;
        }
    };
    let shows = |text: &str| format!("document.body.innerText.includes({text:?})");
    let small = button(OVERLAY, "Open photo 1 of 1, Shoe cleaning 1");
    let replace = button(OVERLAY, "Replace");
    let add = button(OVERLAY, "Add photo of Shoe cleaning 2");

    tab.click(&q("[data-order=\"1\"]")).await;
    let until = "They can be changed until you press Start.";
    tab.must(shows(until), "no words about the photos").await;
    tab.must(format!("!!{add}"), "no button to add a photo")
        .await;
    reads_well("the photos can change").await;
    tab.click(&small).await;
    tab.must(shows("Replace this one instead."), "the last one can go")
        .await;
    reads_well("a photo is open").await;

    let new = light_photo(300, 300);
    let file =
        "document.querySelector('[aria-label=\"Photo instead of this one of Shoe cleaning 1\"]')";
    tab.choose_file(file, "new.jpg", "image/jpeg", &new).await;
    tab.must(
        format!("{small}?.querySelector('img').naturalWidth === {small}?.querySelector('img').naturalHeight"),
        "the photo is not replaced",
    )
    .await;
    let changes = ServicePhotoChange::query().get().await.unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].change, PhotoChange::Replaced);

    // Each of the two has its own Start (028).
    for _ in 0..2 {
        tab.click(&button(OVERLAY, "Start")).await;
        tab.form_closed().await;
        tab.click(&q("[data-order=\"1\"]")).await;
        tab.still().await;
    }
    let locked = "Started. The photos can no longer be changed.";
    tab.must(shows(locked), "the photos can still change").await;
    assert_eq!(tab.js(format!("!!{add}")).await, false);
    reads_well("the photos are locked").await;
    tab.click(&small).await;
    tab.must(shows("Taken"), "no large photo").await;
    assert_eq!(tab.js(format!("!!{replace}")).await, false);
    assert_eq!(tab.failed_loads().await, json!([]));
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// 021 US5: the owner sees each change of a photo and opens the picture that was replaced.
#[laravel::test(app = browser_common::create)]
async fn f021_as5_5_a_replaced_photo_opens_from_its_change(app: Application) {
    let test = "f021_as5_5_a_replaced_photo_opens_from_its_change";
    let Some(chrome) = chrome(test).await else {
        return;
    };
    let _disk = storage::fake("service-photos").unwrap();
    let (old, new) = (light_photo(400, 300), light_photo(300, 300));
    let f = shoes(&app).await;
    let cleaning = asking(line(&f.sells.shoes, 2, 25_000, &[]), "optional", "no", true);
    let mut sale = f.sale(2, &[with_photos(cleaning, &[(&old, 1_000)])], None);
    sale["data"]["order_number"] = json!(1);
    let replace = json!({
        "order": { "key": key(2) }, "line": 1, "piece": 1, "removes": fingerprint(&old),
        "adds": { "sha256": fingerprint(&new), "before_ms": 1_000 },
    });
    let replace = f.ana.record(3, "photos", f.from + 3 * MINUTE, replace);
    assert_eq!(outcomes(&app, &[sale, replace]).await, ["stored", "stored"]);
    let sent = deliver(&app, PHONE_TOKEN, 2, &old).await;
    sent.assert_status(201);
    let change = &ServicePhotoChange::query().get().await.unwrap()[0];
    let order = format!("/orders/{}", change.order_id);
    let shift = Sale::find_or_fail(change.sale_id).await.unwrap().shift_id;
    let shift = format!("/shifts/{}", shift.unwrap());

    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&order).await;
    let axe = axe_source();
    let before = button("main", "Open replaced photo, Shoe cleaning 1");
    let large = format!("document.querySelector('{OVERLAY} img')");
    for page in [&order, &shift] {
        for (width, height) in [PHONE, DESKTOP] {
            tab.resize(width, height).await;
            tab.open(page).await;
            tab.must(format!("!!{before}"), "no change").await;
            tab.fits(page, width).await;
            tab.axe_clean(page, &axe).await;

            tab.tab_to(&before).await;
            tab.enter().await;
            tab.must(format!("{large}?.naturalWidth === 400"), "no old photo")
                .await;
            tab.still().await;
            tab.fits(page, width).await;
            tab.axe_clean(page, &axe).await;
            tab.escape().await;
            tab.form_closed().await;
            tab.must(
                format!("document.activeElement === {before}"),
                "the focus is lost",
            )
            .await;
        }
    }
    assert_eq!(tab.failed_loads().await, json!([]));
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
