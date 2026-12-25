//! 018 in a real browser: a package, with and without a choice, is set up and sold by keyboard
//! alone in a narrow window.

mod browser_common;

use browser_common::*;
use laravel::testing::prelude::*;
use std::time::Duration;

const PARTS: &str = "SELECT count(*) FROM package_parts";

/// The list of items of the part at `at`, counted from 1.
fn part(at: usize) -> String {
    format!("document.querySelector('{OVERLAY} li:nth-of-type({at}) [role=combobox]')")
}

/// The field with how many of `name` are in the package.
fn quantity(name: &str) -> String {
    format!(
        "document.querySelector({:?})",
        format!("input[aria-label=\"How many of {name}\"]")
    )
}

/// Goes to `el` and presses it, with the keyboard only.
async fn enter_on(tab: &Tab, el: &str) {
    tab.tab_to(el).await;
    tab.enter().await;
}

async fn has_focus(tab: &Tab, el: &str, what: &str) {
    tab.must(
        format!("({el}) != null && document.activeElement === ({el})"),
        &format!("{what} has no focus"),
    )
    .await;
}

/// The price in the form.
async fn costs(tab: &Tab, price: &str) {
    tab.must(
        format!("{}.value === {price:?}", q("#item-price")),
        &format!("the price is not {price}"),
    )
    .await;
}

/// Nothing scrolls sideways, on the page or in the form over it, and axe finds nothing.
async fn is_sound(tab: &Tab, path: &str) {
    tab.still().await;
    tab.fits(path, PHONE.0).await;
    let form = "[...document.querySelectorAll('[data-overlay-body]')].every(e => e.scrollWidth <= e.clientWidth)";
    assert_eq!(tab.js(form).await, true, "the form scrolls sideways");
    assert_eq!(tab.small_targets().await, json!([]));
    tab.axe_clean(path, &axe_source()).await;
}

#[laravel::test(app = browser_common::create)]
async fn f018_as1_a_package_is_set_up_by_keyboard_in_a_narrow_window(app: Application) {
    let Some(chrome) = chrome("f018_as1").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    price_list(f.shop, t.owner().id, 3).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let path = format!("/shops/{}/prices", f.shop);
    tab.sign_in(&path).await;

    enter_on(&tab, &button("main", "Add item")).await;
    tab.must(
        format!("{}?.textContent === 'Package'", q("#item-kind")),
        "the form does not open on Package",
    )
    .await;
    is_sound(&tab, &path).await;
    tab.tab_to(&q("#item-name")).await;
    tab.type_keys("Standard").await;

    // A service first, then the first item of another kind.
    let add = button(OVERLAY, "Add an item");
    enter_on(&tab, &add).await;
    has_focus(&tab, &part(1), "the first part").await;
    enter_on(&tab, &add).await;
    has_focus(&tab, &part(2), "the second part").await;
    costs(&tab, "120.00").await;
    enter_on(&tab, &add).await;
    has_focus(&tab, &part(3), "the third part").await;
    costs(&tab, "180.00").await;
    tab.must(
        format!("({add}).disabled"),
        "it offers an item with none left",
    )
    .await;

    enter_on(&tab, &button(OVERLAY, "Remove Item 01")).await;
    has_focus(&tab, &button(OVERLAY, "Remove Item 03"), "the next part").await;
    costs(&tab, "120.00").await;

    // Tab selects what is in a field, so typing replaces it.
    tab.tab_to(&quantity("Item 03")).await;
    tab.type_keys("2").await;
    costs(&tab, "180.00").await;
    tab.tab_to(&q("#item-price")).await;
    tab.type_keys("170").await;
    tab.must(
        format!(
            "{}.textContent.includes('The items cost ₱180.00 separately, ₱10.00 more than the package.')",
            q(OVERLAY)
        ),
        "it does not say how much more",
    )
    .await;
    is_sound(&tab, &path).await;

    enter_on(&tab, &button(OVERLAY, "Use ₱180.00")).await;
    has_focus(&tab, &q("#item-price"), "the price").await;
    costs(&tab, "180.00").await;
    assert_eq!(scalar(PARTS).await, 0, "saved before Save");

    enter_on(&tab, &button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    assert_eq!(scalar(PARTS).await, 2);
    let row = "[...document.querySelectorAll('main [role=listitem]')].find(r => r.innerText.includes('Standard'))";
    let shown = format!("({row})?.innerText.replace(/\\s+/g, ' ')");
    for says in [
        "Package",
        "₱180.00",
        "2 × Item 03, 1 × Item 02",
        "₱180.00 separately",
    ] {
        tab.must(
            format!("({shown} ?? '').includes({says:?})"),
            &format!("the row does not say {says}"),
        )
        .await;
    }
    is_sound(&tab, &path).await;
    chrome.close().await;
}

/// The box before `product` in the list of products to pick from.
fn tick(product: &str) -> String {
    format!(
        "[...document.querySelectorAll('[role=checkbox]')].find(c => c.closest('label, li, div').textContent.includes({product:?}))"
    )
}

/// Moves to the option called `label` in the open list and takes it.
async fn take(tab: &Tab, label: &str) {
    let on = format!(
        "document.querySelector('[role=listbox]')?.contains(document.activeElement) && document.activeElement.textContent.includes({label:?})"
    );
    let steps = Duration::from_millis(500);
    for _ in 0..5 {
        if tab.wait_for(&on, steps).await.is_some() {
            tab.enter().await;
            tab.must(
                "document.querySelector('[role=listbox]') === null",
                "the list stays",
            )
            .await;
            return;
        }
        tab.arrow_down().await;
    }
    panic!("no {label} in the list");
}

#[laravel::test(app = browser_common::create)]
async fn f018_as3_2_a_choice_is_set_up_and_sold_by_keyboard_in_a_narrow_window(app: Application) {
    let Some(chrome) = chrome("f018_as3_2").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let items = price_list(f.shop, t.owner().id, 6).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let path = format!("/shops/{}/prices", f.shop);
    tab.sign_in(&path).await;

    enter_on(&tab, &button("main", "Add item")).await;
    tab.tab_to(&q("#item-name")).await;
    tab.type_keys("Full").await;
    enter_on(&tab, &button(OVERLAY, "Add an item")).await;
    has_focus(&tab, &part(1), "the first part").await;
    enter_on(&tab, &button(OVERLAY, "Add a choice")).await;
    let name = format!("document.querySelector('{OVERLAY} li:nth-of-type(2) input[id$=-name]')");
    has_focus(&tab, &name, "the name of the choice").await;
    tab.type_keys("Detergent").await;

    // Not finished: the server says what is missing, and the form stays.
    enter_on(&tab, &button(OVERLAY, "Add the item")).await;
    tab.must(
        format!(
            "{}.textContent.includes('A choice needs two different products or more.')",
            q(OVERLAY)
        ),
        "it does not say that products are missing",
    )
    .await;
    assert_eq!(scalar(PARTS).await, 0);

    let products = format!("document.querySelector('{OVERLAY} [id$=-products][type=button]')");
    enter_on(&tab, &products).await;
    for product in ["Item 03", "Item 06"] {
        tab.tab_to(&tick(product)).await;
        tab.space().await;
        let ticked = format!(
            "({}).getAttribute('aria-checked') === 'true'",
            tick(product)
        );
        tab.must(ticked, &format!("{product} is not ticked")).await;
    }
    is_sound(&tab, &path).await;
    tab.escape().await;
    has_focus(&tab, &products, "the products").await;
    assert!(tab.form_is_open().await, "Escape closed the form too");
    costs(&tab, "120.00").await;
    is_sound(&tab, &path).await;
    enter_on(&tab, &button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    assert_eq!(scalar(PARTS).await, 2);

    let counter = format!("/shops/{}/counter", f.shop);
    tab.open(&counter).await;
    let sale = "form[aria-label=\"New sale\"]";
    let on_sale = format!(
        "[...document.querySelectorAll({:?})]",
        format!("{sale} [aria-label=Items] button")
    );
    enter_on(
        &tab,
        &format!("{on_sale}.find(b => b.textContent.includes('Full'))"),
    )
    .await;
    let pick = q(&format!("{sale} [role=combobox][id*=-pick-]"));
    tab.must(
        format!("({pick})?.textContent.includes('Item 03')"),
        "it does not start with the usual one",
    )
    .await;
    enter_on(&tab, &pick).await;
    take(&tab, "Item 06").await;
    is_sound(&tab, &counter).await;
    enter_on(&tab, &button(sale, "Record sale")).await;
    assert_eq!(eventually("SELECT count(*) FROM sales", 1).await, 1);
    let left = "SELECT count(*) FROM stock_entries e JOIN catalogue_items i ON i.id = e.item_id
        WHERE e.type = 'sold' AND e.delta = -1 AND i.name = 'Item 06'";
    assert_eq!(scalar(left).await, 1, "of {} items", items.len());
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
