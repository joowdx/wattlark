//! 016 User Story 1 in a real browser, the Price list itself: an empty one, one row for each item
//! in a narrow window, and columns with buttons in a wide one.

mod browser_common;

use browser_common::*;
use laravel::testing::prelude::*;

const ROWS: &str = "main [role=listitem]";

/// Opens an item's menu, once the last one has faded out and nothing is being saved, and presses
/// `label` in it.
async fn pick(tab: &Tab, menu: &str, label: &str) {
    tab.must(
        format!("document.querySelector('[role=menu]') === null && ({menu})?.disabled === false"),
        "the menu is off",
    )
    .await;
    tab.click(menu).await;
    let choice = menu_item(label);
    tab.must(format!("({choice}) != null"), &format!("no {label}"))
        .await;
    tab.click(&choice).await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_8_an_empty_list_says_so_and_offers_add_item(app: Application) {
    let Some(chrome) = chrome("f016_as1_8").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/items", f.shop)).await;
    tab.must(
        "document.querySelector('main').innerText.includes('There are no items yet')",
        "it does not say so",
    )
    .await;
    assert!(!tab.form_is_open().await, "a form opened by itself");

    let add = button("main", "Add item");
    tab.open_form(&add, "Add item").await;
    tab.fill("#item-name", "Folding").await;
    tab.fill("#item-price", "60").await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    tab.must(
        "document.querySelector('main tbody')?.textContent.includes('Folding')",
        "the item is not on the list",
    )
    .await;
    // The button that opened the form went with the empty list.
    tab.must(
        format!("document.activeElement === ({add})"),
        "Add item has no focus",
    )
    .await;
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_as1_9_one_row_for_each_item_in_a_narrow_window(app: Application) {
    let Some(chrome) = chrome("f016_as1_9").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let items = price_list(f.shop, t.owner().id, 12).await;
    t.clock.advance(60_000);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let path = format!("/shops/{}/items", f.shop);
    tab.sign_in(&path).await;

    for width in [360, 480, 660, 820] {
        tab.resize(width, 800).await;
        tab.open(&path).await;
        tab.fits(&path, width).await;
        let rows = tab
            .js(format!(
                "[...document.querySelectorAll('{ROWS}')].map(r => r.getBoundingClientRect())
                   .map(r => [r.top, r.bottom])"
            ))
            .await;
        let rows = rows.as_array().unwrap();
        assert_eq!(rows.len(), 12, "{width}: not a row for each item");
        let six = rows[5][1].as_f64().unwrap() - rows[0][0].as_f64().unwrap();
        assert!(six <= 400.0, "{width}: six rows take {six} px");
        assert_eq!(
            tab.js("document.querySelector('main table')").await,
            json!(null)
        );
    }

    tab.resize(PHONE.0, PHONE.1).await;
    tab.open(&path).await;
    let product = &items[2];
    let text = format!(
        "document.getElementById('item-{}').innerText.replace(/\\s+/g, ' ').trim()",
        product.id
    );
    let text = tab.js(&text).await;
    for part in ["Item 03", "Product · 0 on hand", "60.00", "per sachet"] {
        assert!(
            text.as_str().unwrap().contains(part),
            "no {part:?} in {text}"
        );
    }
    let buttons = format!(
        "document.querySelectorAll('[id=\"item-{}\"] button').length",
        product.id
    );
    assert_eq!(tab.js(buttons).await, 1);

    let menu = item_menu(product);
    tab.click(&menu).await;
    tab.must(
        "/60\\.00 since /.test(document.querySelector('[role=menu]')?.textContent)",
        "the menu does not say since when",
    )
    .await;
    tab.open_form(&menu_item("Edit"), "Edit Item 03").await;
    tab.click(&button(OVERLAY, "Cancel")).await;
    tab.form_closed().await;
    tab.must(
        format!("document.activeElement === ({menu})"),
        "the menu's button has no focus",
    )
    .await;

    let retired = "SELECT count(*) FROM catalogue_items WHERE name = 'Item 03' AND NOT active";
    pick(&tab, &menu, "Retire").await;
    tab.asks("Retire Item 03?").await;
    tab.answer("Retire").await;
    tab.form_closed().await;
    assert_eq!(eventually(retired, 1).await, 1, "not retired");
    tab.must(
        format!(
            "document.getElementById('item-{}').innerText.includes('Retired')",
            product.id
        ),
        "the row does not say Retired",
    )
    .await;
    pick(&tab, &menu, "Put back").await;
    assert_eq!(eventually(retired, 0).await, 0, "not put back");

    tab.resize(821, 800).await;
    tab.open(&path).await;
    tab.fits(&path, 821).await;
    for does in ["Edit", "Retire"] {
        let there = format!("({}) != null", item_button(product, does));
        assert_eq!(tab.js(there).await, true, "no {does} at 821 px");
    }
    assert_eq!(
        tab.js("document.querySelectorAll('main thead th').length")
            .await,
        4
    );
    chrome.close().await;
}
