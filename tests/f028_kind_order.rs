//! 028 US6: the owner's order of the kinds, on the Counter, in Prices and in what the app gets.

use crate::f028_setup;

use app::models::{CatalogueItem, ItemKind};
use f028_setup::f010::{self, api_get};
use f028_setup::f014::Kit;
use f028_setup::f024::{history, owner_page, says};
use f028_setup::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const AT_FIRST: [&str; 5] = ["washer", "dryer", "package", "service", "product"];
const PRODUCTS_FIRST: [&str; 5] = ["product", "service", "washer", "dryer", "package"];

/// The shop with something of each kind.
async fn shop() -> Kit {
    let kit = f010::kit().await;
    f018::standard(&kit).await;
    kit
}

/// The kinds of `items` as they come, each once.
fn kinds(items: &Value) -> Vec<String> {
    let items = items.as_array().unwrap().iter();
    let mut kinds: Vec<_> = items
        .map(|i| i["kind"].as_str().unwrap().to_owned())
        .collect();
    kinds.dedup();
    kinds
}

/// Everywhere the kinds and the items are in the order of `expected`.
async fn assert_order(app: &Application, kit: &Kit, expected: [&str; 5]) {
    let token = kit.session(&kit.pos.ana).await;
    let app_has = api_get(app, "/catalogue", &token).await.json();
    assert_eq!(app_has["kinds"], json!(expected));
    assert_eq!(kinds(&app_has["items"]), expected);
    for path in ["/prices", "/counter"] {
        let page = owner_page(app, kit, path).await;
        assert_eq!(page.prop("kinds"), Some(&json!(expected)), "{path}");
        assert_eq!(kinds(page.prop("items").unwrap()), expected, "{path}");
    }
}

#[laravel::test]
async fn f028_as6_2_a_new_order_is_on_sale_the_counter_and_prices(app: Application) {
    let kit = shop().await;
    let body = json!({ "kinds": PRODUCTS_FIRST });
    let url = kit.pos.path("/kinds/order");
    assert_saved(&sent(&app, &kit, "PUT", &url, body).await);
    assert_order(&app, &kit, PRODUCTS_FIRST).await;
    let said = json!(history(&app, &kit).await).to_string();
    let words = "Order on Sale: Products, Services, Wash, Dry, Packages";
    assert!(said.contains(words), "{said}");
}

#[laravel::test]
async fn f028_as6_4_a_shop_that_set_no_order_is_as_before(app: Application) {
    let kit = shop().await;
    assert_order(&app, &kit, AT_FIRST).await;
}

#[laravel::test]
async fn f028_as6_2_an_order_has_all_five_kinds_also_without_packages(app: Application) {
    let kit = f010::kit().await;
    let url = kit.pos.path("/kinds/order");
    for kinds in [
        json!([]),
        json!(["product", "service", "washer", "dryer"]),
        json!(["product", "product", "service", "washer", "dryer"]),
    ] {
        let page = sent(&app, &kit, "PUT", &url, json!({ "kinds": kinds })).await;
        let said = says(&page, "kinds");
        assert_eq!(
            said.as_deref(),
            Some("The order needs all five kinds, each once.")
        );
    }
    let body = json!({ "kinds": PRODUCTS_FIRST });
    assert_saved(&sent(&app, &kit, "PUT", &url, body).await);
    let counter = owner_page(&app, &kit, "/counter").await;
    assert_eq!(counter.prop("kinds"), Some(&json!(PRODUCTS_FIRST)));
    let packages = CatalogueItem::query().filter(CatalogueItem::kind.eq(ItemKind::Package));
    assert_eq!(packages.count().await.unwrap(), 0);
}
