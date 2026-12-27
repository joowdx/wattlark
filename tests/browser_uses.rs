//! 027 in a real browser, at three widths: a service that uses a product is set up and sold, what
//! only the shop uses is Not sold, and the stock says what used it.

use crate::browser_common;

use app::models::CatalogueItem;
use browser_common::*;
use laravel::testing::prelude::*;

const SALE: &str = "form[aria-label=\"New sale\"]";

/// Nothing scrolls sideways, on the page or in the form over it, every control can be touched, and
/// axe finds nothing.
async fn is_sound(tab: &Tab, path: &str, width: i64) {
    tab.still().await;
    tab.fits(path, width).await;
    let form = "[...document.querySelectorAll('[data-overlay-body]')].every(e => e.scrollWidth <= e.clientWidth)";
    assert_eq!(tab.js(form).await, true, "{path}: the form at {width} px");
    if width < DESKTOP.0 {
        assert_eq!(tab.small_targets().await, json!([]), "{path} at {width} px");
    }
    tab.axe_clean(path, &axe_source()).await;
}

async fn says(tab: &Tab, scope: &str, text: &str) {
    let shown = format!("{}?.innerText.replace(/\\s+/g, ' ')", q(scope));
    tab.must(
        format!("({shown} ?? '').includes({text:?})"),
        &format!("it does not say {text}"),
    )
    .await;
}

/// Adds the service `name`, which uses 20 of `product` each time.
async fn add_service(tab: &Tab, path: &str, width: i64, name: &str, product: &CatalogueItem) {
    tab.open_form(&button("main", "Add item"), "Add item").await;
    tab.choose("item-kind", "Service").await;
    tab.fill("#item-name", name).await;
    tab.fill("#item-price", "60").await;
    tab.click(&button(OVERLAY, "Add a product")).await;
    let choice = format!(
        "[...document.querySelectorAll('[role=option]')].find(o => o.textContent.includes({:?}))",
        product.name
    );
    tab.click(&choice).await;
    let amount = format!("[id$=\"-use-{}\"]", product.id);
    tab.must(
        format!("document.activeElement === {}", q(&amount)),
        "the amount has no focus",
    )
    .await;
    tab.fill(&amount, "20").await;
    is_sound(tab, path, width).await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    says(tab, "main", &format!("20 sachet {}", product.name)).await;
    is_sound(tab, path, width).await;
}

/// Adds the product `name`, which is Not sold and comes in jugs.
async fn add_supply(tab: &Tab, path: &str, width: i64, name: &str) {
    tab.open_form(&button("main", "Add item"), "Add item").await;
    tab.choose("item-kind", "Product").await;
    tab.fill("#item-name", name).await;
    tab.fill("#item-unit", "ml").await;
    tab.click(&button("#item-sold", "Not sold")).await;
    tab.fill("#item-pack-name", "jug").await;
    tab.fill("#item-pack-units", "4000").await;
    is_sound(tab, path, width).await;
    tab.click(&button(OVERLAY, "Add the item")).await;
    tab.form_closed().await;
    says(tab, "main", name).await;
    says(tab, "main", "Nothing uses it yet").await;
}

/// Sells two of `service`, more than the 24 units there are allow: it is only warned.
async fn sell_two(tab: &Tab, path: &str, width: i64, service: &str, product: &CatalogueItem) {
    tab.open(path).await;
    let tile = format!(
        "[...document.querySelectorAll({:?})].find(b => b.textContent.includes({service:?}))",
        format!("{SALE} [aria-label=Items] button")
    );
    for _ in 0..2 {
        tab.click(&tile).await;
    }
    let warned = format!("{}: only 24 left in stock", product.name);
    says(tab, SALE, &warned).await;
    is_sound(tab, path, width).await;
    let before = scalar("SELECT count(*) FROM sales").await;
    tab.click(&button(SALE, "Record sale")).await;
    let sales = eventually("SELECT count(*) FROM sales", before + 1).await;
    assert_eq!(sales, before + 1);
}

#[laravel::test(app = browser_common::create)]
async fn f027_a_service_uses_a_product_at_every_width(app: Application) {
    let Some(chrome) = chrome("f027_uses").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let items = price_list(f.shop, t.owner().id, 9).await;
    let server = serve(&app).await;
    let tab = chrome.tab(&server, PHONE).await;
    let page = |name: &str| format!("/shops/{}/{name}", f.shop);
    let (prices, counter, stock) = (page("prices"), page("counter"), page("stock"));
    tab.sign_in(&prices).await;

    let products = items.iter().skip(2).step_by(3);
    for ((width, height), product) in [PHONE, TABLET, DESKTOP].into_iter().zip(products) {
        tab.resize(width, height).await;
        tab.open(&prices).await;
        let service = format!("Folding {width}");
        add_service(&tab, &prices, width, &service, product).await;
        add_supply(&tab, &prices, width, &format!("Cleaner {width}")).await;
        sell_two(&tab, &counter, width, &service, product).await;

        tab.open(&stock).await;
        says(&tab, "main", &format!("Cleaner {width}")).await;
        is_sound(&tab, &stock, width).await;
        let of_product = format!("/items/{}/stock", product.id);
        tab.open(&of_product).await;
        says(&tab, "main", &format!("By {service}")).await;
        is_sound(&tab, &of_product, width).await;
        let left = format!(
            "SELECT sum(delta) FROM stock_entries WHERE item_id = '{}'",
            product.id
        );
        assert_eq!(scalar(&left).await, 24 - 2 * 20);
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
