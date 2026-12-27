//! 021 User Story 1 in a real browser: what a service asks for is chosen in its form, kept, and
//! said in the price list, from 360 pixels wide.

use crate::browser_common;

use app::models::CatalogueItem;
use browser_common::*;
use laravel::testing::prelude::*;

const PHOTO: &str = "#item-asks-photo";
const NAME: &str = "#item-asks-name";

/// The choice `label` of the group at `group`.
fn choice(group: &str, label: &str) -> String {
    format!(
        "[...document.querySelectorAll('{group} [role=radio]')].find(e => e.textContent === {label:?})"
    )
}

/// The form fits, its targets are large enough and axe finds nothing in it.
async fn check(tab: &Tab, path: &str, width: i64, axe: &str) {
    tab.fits(path, width).await;
    assert_eq!(tab.small_targets().await, json!([]), "{width}");
    tab.axe_clean(path, axe).await;
}

#[laravel::test(app = browser_common::create)]
async fn f021_as1_1_a_service_is_told_what_to_ask_for_and_keeps_it(app: Application) {
    let Some(chrome) = chrome("f021_as1_1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let axe = axe_source();
    let tab = chrome.tab(&server, DESKTOP).await;
    let path = format!("/shops/{}/prices", f.shop);
    tab.sign_in(&path).await;

    let add = button("main", "Add item");
    tab.open_form(&add, "Add item").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-name", "Shoe cleaning").await;
    tab.fill("#item-price", "250").await;
    tab.click(&choice(PHOTO, "Required")).await;
    tab.click(&choice(NAME, "Optional")).await;
    tab.choose("item-queue", "Services").await;
    check(&tab, &path, DESKTOP.0, &axe).await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    let saved = "SELECT count(*) FROM catalogue_items WHERE name = 'Shoe cleaning' \
                 AND asks_photo = 'required' AND asks_name = 'optional' AND tracked AND queue_id = shop_id";
    assert_eq!(eventually(saved, 1).await, 1, "not saved as chosen");

    let shoes = CatalogueItem::query()
        .filter(CatalogueItem::name.eq("Shoe cleaning".to_owned()))
        .first()
        .await
        .unwrap()
        .unwrap();
    let signs = format!(
        "[...document.querySelectorAll('[id=\"item-{}\"] [data-slot=badge]')].map(b => b.textContent).join()",
        shoes.id
    );
    for (width, edit) in [
        (DESKTOP.0, item_button(&shoes, "Edit")),
        (360, item_menu(&shoes)),
    ] {
        tab.resize(width, 800).await;
        tab.open(&path).await;
        tab.must(
            format!(
                "{signs} === 'Photo,Name (optional)' && document.getElementById('item-{}').textContent.includes('Services')",
                shoes.id
            ),
            "the list does not say what it asks for",
        )
        .await;
        tab.fits(&path, width).await;
        if width == 360 {
            tab.click(&edit).await;
            tab.open_form(&menu_item("Edit"), "Edit Shoe cleaning")
                .await;
        } else {
            tab.open_form(&edit, "Edit Shoe cleaning").await;
        }
        let on = format!(
            "[...document.querySelectorAll('[id=\"item-{}-asks-photo\"], [id=\"item-{}-asks-name\"]')]
               .map(g => g.querySelector('[aria-checked=true]').textContent).join()",
            shoes.id, shoes.id
        );
        assert_eq!(tab.js(on).await, "Required,Optional");
        let queue = format!(
            "document.getElementById('item-{}-queue').textContent",
            shoes.id
        );
        assert_eq!(tab.js(queue).await, "Services");
        check(&tab, &path, width, &axe).await;
        tab.click(&button(OVERLAY, "Cancel")).await;
        tab.form_closed().await;
    }
    chrome.close().await;
}
