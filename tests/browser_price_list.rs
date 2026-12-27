//! 016 User Story 1 in a real browser, the Price list itself: an empty one, one row for each item
//! in a narrow window, and columns with buttons in a wide one.

use crate::browser_common;

use app::models::Shop;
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

/// The button that shows the active or the retired items.
fn view(says: &str) -> String {
    format!(
        "[...document.querySelectorAll('main [role=radio]')].find(b => b.textContent.trim() === {says:?})"
    )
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
    tab.sign_in(&format!("/shops/{}/prices", f.shop)).await;
    tab.must(
        "document.querySelector('main').innerText.includes('There are no items yet')",
        "it does not say so",
    )
    .await;
    assert!(!tab.form_is_open().await, "a form opened by itself");

    let add = button("main", "Add item");
    tab.open_form(&add, "Add item").await;
    tab.choose("item-kind", "Service").await;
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
    // What was sold can be retired, and the rest deleted.
    let shop = Shop::find(f.shop).await.unwrap().unwrap();
    a_sale_of(&shop, t.owner(), &items[2], app::support::now_ms()).await;
    t.clock.advance(60_000);
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let path = format!("/shops/{}/prices", f.shop);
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
    for part in ["Item 03", "Product · 24 on hand", "60.00", "per sachet"] {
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
    let row = format!("document.getElementById('item-{}')", product.id);
    tab.must(format!("{row} === null"), "still with the active ones")
        .await;
    tab.click(&view("Retired (1)")).await;
    tab.must(
        format!("{row}?.innerText.includes('Retired')"),
        "the row does not say Retired",
    )
    .await;
    pick(&tab, &menu, "Put back").await;
    assert_eq!(eventually(retired, 0).await, 0, "not put back");
    tab.must(
        "document.querySelector('main').innerText.includes('No retired items.')",
        "it does not say that none is retired",
    )
    .await;
    tab.click(&view("Active (12)")).await;

    let menu = item_menu(&items[0]);
    pick(&tab, &menu, "Delete").await;
    tab.asks("Delete Item 01?").await;
    tab.answer("Delete").await;
    tab.form_closed().await;
    let gone = "SELECT count(*) FROM catalogue_items WHERE name = 'Item 01' AND dropped_ms > 0";
    assert_eq!(eventually(gone, 1).await, 1, "not deleted");
    tab.must(
        format!("document.getElementById('item-{}') === null", items[0].id),
        "it is still on the list",
    )
    .await;

    tab.resize(821, 800).await;
    tab.open(&path).await;
    tab.fits(&path, 821).await;
    let offered = [
        (product, "Edit"),
        (product, "Retire"),
        (&items[1], "Edit"),
        (&items[1], "Delete"),
    ];
    for (item, does) in offered {
        let there = format!("({}) != null", item_button(item, does));
        assert_eq!(tab.js(there).await, true, "no {does} at 821 px");
    }
    assert_eq!(
        tab.js("document.querySelectorAll('main thead th').length")
            .await,
        4
    );
    chrome.close().await;
}

/// The boxes of what `selector` finds in the open form, as `[left, top, width, height]`.
async fn boxes(tab: &Tab, selector: &str) -> Vec<[f64; 4]> {
    let found = tab
        .js(format!(
            "[...document.querySelectorAll('{OVERLAY} {selector}')].map(e => e.getBoundingClientRect())
               .map(r => [r.left, r.top, r.width, r.height])"
        ))
        .await;
    serde_json::from_value(found).expect("boxes")
}

fn choice(label: &str) -> String {
    format!("document.querySelector('{OVERLAY} [role=radio][aria-label=\"{label}\"]')")
}

#[laravel::test(app = browser_common::create)]
async fn f016_fr017_the_picture_and_its_choices_at_every_width(app: Application) {
    let Some(chrome) = chrome("f016_fr017").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    let path = format!("/shops/{}/prices", f.shop);
    tab.sign_in(&path).await;

    for width in [360, 480, 660, 820, 821, 1280] {
        tab.resize(width, 900).await;
        tab.open(&path).await;
        let add = button("main", "Add item");
        tab.open_form(&add, "Add item").await;
        tab.choose("item-kind", "Product").await;
        tab.still().await;

        let icons = boxes(&tab, "[data-choices=icon] [role=radio]").await;
        assert_eq!(icons.len(), 13, "{width}: icons");
        for [_, _, w, h] in icons {
            assert!((44.0..=64.0).contains(&w), "{width}: an icon {w} px wide");
            assert!((w - h).abs() <= 1.0, "{width}: an icon {w} by {h}");
        }
        let colours = boxes(&tab, "[data-choices=colour] [role=radio]").await;
        assert_eq!(colours.len(), 13, "{width}: colors");
        for [_, _, w, h] in colours {
            assert_eq!((w, h), (44.0, 44.0), "{width}: a color");
        }

        let [_, top, _, height] = boxes(&tab, "[data-part=picture] [data-picture]").await[0];
        let [_, label, ..] = boxes(&tab, "label[for=item-name]").await[0];
        let [_, price, _, tall] = boxes(&tab, "#item-price").await[0];
        assert!(
            (top - label).abs() <= 2.0,
            "{width}: it starts at {top}, Name at {label}"
        );
        assert!(
            (top + height - price - tall).abs() <= 2.0,
            "{width}: it ends at {}, Price at {}",
            top + height,
            price + tall
        );
    }
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f016_fr017_a_picture_is_chosen_by_keyboard_alone(app: Application) {
    let Some(chrome) = chrome("f016_fr017_keyboard").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, DESKTOP).await;
    tab.sign_in(&format!("/shops/{}/prices", f.shop)).await;
    let add = button("main", "Add item");
    tab.open_form(&add, "Add item").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-name", "Shoe cleaning").await;
    tab.fill("#item-price", "120").await;

    // One stop for the icons and one for the colors; the arrows move inside each. With no other
    // item yet there is no add-on to add.
    let focused = |label: &str| format!("document.activeElement === {}", choice(label));
    for _before in [
        "variants", "uses", "sold", "one only", "photo", "name", "tracking",
    ] {
        tab.tab_on().await;
    }
    tab.tab_on().await;
    tab.must(focused("Stars"), "Tab does not reach the icons")
        .await;
    tab.arrow_right().await;
    tab.must(focused("Shoe"), "the arrow does not move").await;
    tab.space().await;
    tab.tab_on().await;
    tab.must(focused("Teal"), "Tab does not reach the colors")
        .await;
    tab.arrow_right().await;
    tab.must(focused("Violet"), "the arrow does not move").await;
    tab.arrow_right().await;
    tab.must(focused("Pink"), "the arrow does not move").await;
    tab.space().await;
    tab.tab_on().await;
    tab.enter().await;
    tab.form_closed().await;

    let saved = "SELECT count(*) FROM catalogue_items
                 WHERE name = 'Shoe cleaning' AND icon = 'shoe' AND colour = 1";
    assert_eq!(eventually(saved, 1).await, 1, "not saved as chosen");
    chrome.close().await;
}
