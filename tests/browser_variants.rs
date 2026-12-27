//! 025 in a real browser: an item with variants is set up by keyboard alone in a narrow window, and
//! found and sold by its search; and every screen that shows variants is sound at each width.

use crate::browser_common;
use crate::f003_common;

use browser_common::*;
use f003_common::{Pos, pos};
use laravel::testing::prelude::*;
use serde_json::Value;

const VARIANTS: &str = "SELECT count(*) FROM catalogue_items WHERE family_id IS NOT NULL";
const FORM: &str = "form[aria-label=\"New sale\"]";
const PRICES: &str = "main [aria-label=Prices]";

/// Goes to `el` and presses it, with the keyboard only.
async fn enter_on(tab: &Tab, el: &str) {
    tab.tab_to(el).await;
    tab.enter().await;
}

async fn type_in(tab: &Tab, el: &str, text: &str) {
    tab.tab_to(el).await;
    tab.type_keys(text).await;
}

/// The control in the open form that has a label with this text.
fn labelled(label: &str) -> String {
    format!(
        "[...document.querySelectorAll('{OVERLAY} label')].find(l => l.textContent.trim() === {label:?})?.control"
    )
}

/// The text of `selector` has `words`.
async fn says(tab: &Tab, selector: &str, words: &str) {
    let text = format!("({}?.innerText ?? '').replace(/\\s+/g, ' ')", q(selector));
    tab.must(
        format!("({text}).includes({words:?})"),
        &format!("{selector} does not say {words}"),
    )
    .await;
}

/// Nothing scrolls sideways, on the page or in what is over it, every control is at least 44 px
/// tall, and axe finds nothing.
async fn is_sound(tab: &Tab, what: &str, width: i64) {
    tab.still().await;
    tab.fits(what, width).await;
    let form = "[...document.querySelectorAll('[data-overlay-body], [role=dialog]')].every(e => e.scrollWidth <= e.clientWidth)";
    assert_eq!(
        tab.js(form).await,
        true,
        "{what} scrolls sideways at {width} px"
    );
    assert_eq!(tab.small_targets().await, json!([]), "{what} at {width} px");
    tab.axe_clean(what, &axe_source()).await;
}

/// Two options, of which the second has a value that the first does not come in.
fn laces() -> Value {
    let variant = |colour: usize, length: usize, on: bool, opening: i64| {
        json!({ "values": [colour, length], "on": on, "price_minor": 4_500 * length,
            "opening": opening, "low_stock": 5 })
    };
    let option = |name: &str, values: [&str; 2]| {
        let values = values.map(|name| json!({ "id": null, "name": name }));
        json!({ "id": null, "name": name, "values": values })
    };
    json!({
        "name": "Shoe Laces", "kind": "product", "unit": "pair", "colour": 3,
        "variants": {
            "options": [option("Colour", ["White", "Black"]), option("Length", ["90 cm", "120 cm"])],
            "variants": [
                variant(1, 1, true, 24), variant(1, 2, true, 3),
                variant(2, 1, true, 12), variant(2, 2, false, 0),
            ],
        },
    })
}

async fn add(app: &Application, p: &Pos, body: &Value) {
    let list = p.path("/prices");
    let answer = app.post(&list).acting_as(&p.owner).from(&list);
    let answer = answer.json(body).header("accept", "text/html");
    answer.follow_redirects().await.assert_ok();
}

/// SC-001, SC-004: as the owner does it, without a mouse.
#[laravel::test(app = browser_common::create)]
async fn f025_as1_2_an_item_in_two_sizes_is_set_up_and_sold_by_keyboard(app: Application) {
    let Some(chrome) = chrome("f025_as1_2").await else {
        return;
    };
    let p = pos().await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let path = p.path("/prices");
    tab.sign_in_as_factory_owner(&path).await;

    enter_on(&tab, &button("main", "Add item")).await;
    tab.must(format!("{} !== null", q("#item-kind")), "no form")
        .await;
    tab.still().await;
    tab.choose("item-kind", "Product").await;
    type_in(&tab, &q("#item-name"), "Fabric Mist").await;
    tab.tab_to(&q("#item-variants")).await;
    tab.space().await;
    type_in(&tab, &labelled("Option 1"), "Size").await;
    for size in ["100 ml", "200 ml"] {
        type_in(&tab, &labelled("Values"), size).await;
        tab.enter().await;
        says(
            &tab,
            &format!("{OVERLAY} [aria-label=\"All variants\"]"),
            size,
        )
        .await;
    }
    for (label, typed) in [
        ("Price of 100 ml", "120"),
        ("On shelf of 100 ml", "8"),
        ("Price of 200 ml", "200"),
        ("On shelf of 200 ml", "3"),
    ] {
        type_in(&tab, &labelled(label), typed).await;
    }
    type_in(&tab, &q("#item-unit"), "bottle").await;
    is_sound(&tab, "the form", PHONE.0).await;
    enter_on(&tab, &button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    assert_eq!(scalar(VARIANTS).await, 2);

    says(&tab, PRICES, "₱120.00 to ₱200.00").await;
    enter_on(&tab, &button("main", "Variants of Fabric Mist")).await;
    says(
        &tab,
        "ul[aria-label=\"Variants of Fabric Mist\"]",
        "200 ml 3 on hand",
    )
    .await;
    is_sound(&tab, "Prices", PHONE.0).await;

    // Two words find it, and one press adds it.
    tab.open(&p.counter()).await;
    type_in(&tab, &q("[aria-label=\"Search items\"]"), "mist 200").await;
    let found = format!("{FORM} [aria-label=Found]");
    says(&tab, &found, "Fabric Mist, 200 ml").await;
    is_sound(&tab, "the search", PHONE.0).await;
    enter_on(&tab, &q(&format!("{found} button"))).await;
    enter_on(&tab, &button(FORM, "Record sale")).await;
    let sold = "SELECT count(*) FROM sale_lines WHERE item_name = 'Fabric Mist, 200 ml'";
    assert_eq!(eventually(sold, 1).await, 1);
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}

/// FR-025: the form, Prices, the Counter, Stock and Item totals.
#[laravel::test(app = browser_common::create)]
async fn f025_fr025_every_screen_with_variants_at_three_widths(app: Application) {
    let Some(chrome) = chrome("f025_fr025").await else {
        return;
    };
    let p = pos().await;
    add(&app, &p, &laces()).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in_as_factory_owner(&p.counter()).await;

    for (width, height) in [PHONE, TABLET, DESKTOP] {
        tab.resize(width, height).await;
        tab.open(&p.path("/prices")).await;
        tab.click(&button("main", "Variants of Shoe Laces")).await;
        says(&tab, PRICES, "Black, 120 cm").await;
        is_sound(&tab, "Prices", width).await;
        if width < DESKTOP.0 {
            tab.click(&button("main", "Actions for Shoe Laces")).await;
            tab.must(format!("{} != null", menu_item("Edit")), "no menu")
                .await;
            tab.click(&menu_item("Edit")).await;
        } else {
            tab.click(&button("main", "Edit Shoe Laces")).await;
        }
        says(&tab, OVERLAY, "4 variants").await;
        is_sound(&tab, "the form", width).await;

        tab.open(&p.counter()).await;
        let card = format!(
            "[...document.querySelectorAll('{FORM} [aria-label=Items] button')].find(b => b.textContent.includes('Shoe Laces'))"
        );
        tab.click(&card).await;
        says(&tab, "[role=dialog]", "120 cm").await;
        is_sound(&tab, "the variants to pick", width).await;
        let value = |name: &str| {
            format!(
                "[...document.querySelectorAll('[role=dialog] [role=radio]')].find(r => r.textContent.startsWith({name:?}))"
            )
        };
        tab.click(&value("White")).await;
        tab.click(&value("90 cm")).await;
        tab.must(
            "document.querySelector('[role=dialog]') === null",
            "still open",
        )
        .await;
        is_sound(&tab, "the sale", width).await;
        let before = scalar("SELECT count(*) FROM sales").await;
        tab.click(&button(FORM, "Record sale")).await;
        let sales = "SELECT count(*) FROM sales";
        assert_eq!(eventually(sales, before + 1).await, before + 1);

        for page in ["/stock", "/items"] {
            tab.open(&p.path(page)).await;
            says(&tab, "main", "Shoe Laces").await;
            is_sound(&tab, page, width).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
