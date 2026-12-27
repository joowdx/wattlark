//! 003 AS2-5 to AS2-7 and research R3: the price list and the shop's currency. A price change
//! appends a price; past sales keep what they were sold at.

use crate::f003_common;

use app::models::{AuditEntry, CatalogueItem, ItemPrice};
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn on_sale(p: &Pos) -> Vec<(String, i64)> {
    CatalogueItem::on_sale(p.shop.id)
        .await
        .unwrap()
        .into_iter()
        .map(|(item, price)| (item.name, price.price_minor))
        .collect()
}

#[laravel::test]
async fn f003_as2_5_a_price_change_applies_to_new_sales_only(app: Application) {
    let p = pos().await;
    let earlier = past_sale(&p, &p.wash, 6_000).await;
    let list = p.path("/prices");
    app.patch(format!("/items/{}", p.wash.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("price", "70.00")])
        .await
        .assert_redirect_to(&list);

    assert!(on_sale(&p).await.contains(&("Wash".into(), 7_000)));
    let line = earlier.lines().await.unwrap().remove(0);
    assert_eq!(
        (line.unit_price_minor, line.line_total_minor),
        (6_000, 6_000)
    );
    assert_eq!(ItemPrice::query().count().await.unwrap(), 4);

    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(p.wash.id))
        .order_by(AuditEntry::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("item", "set_price")
    );
    let data = entry.data_json();
    assert_eq!(
        (&data["price_minor"], &data["previous_minor"]),
        (&json!(7_000), &json!(6_000))
    );

    app.get(&list)
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("Catalogue")
        .equals(
            "kinds",
            ["package", "washer", "dryer", "service", "product"],
        )
        .first("items", |i| {
            i.equals("name", "Detergent")
                .equals("kind", "service")
                .equals("active", true)
                .equals("price", json!({ "minor": 1_500, "text": "₱15.00" }))
                .etc()
        });
}

#[laravel::test]
async fn f003_as2_6_a_retired_item_leaves_the_counter_but_not_past_sales(app: Application) {
    let p = pos().await;
    let earlier = past_sale(&p, &p.detergent, 1_500).await;
    let list = p.path("/prices");
    app.patch(format!("/items/{}", p.detergent.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("active", "0")])
        .await
        .assert_redirect_to(&list);

    let names: Vec<String> = on_sale(&p).await.into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["Wash", "Dry"]);
    assert_eq!(earlier.lines().await.unwrap()[0].item_name, "Detergent");
    app.get(&list)
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .first("items", |i| {
            i.equals("name", "Detergent").equals("active", false).etc()
        });

    // Back on the list.
    app.patch(format!("/items/{}", p.detergent.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("active", "1")])
        .await
        .assert_redirect_to(&list);
    assert_eq!(on_sale(&p).await.len(), 3);
}

#[laravel::test]
async fn f003_as2_7_bad_prices_are_refused(app: Application) {
    let p = pos().await;
    let list = p.path("/prices");
    let items = count("catalogue_items").await;
    let prices = count("item_prices").await;
    for bad in ["-5", "0", "0.00", "1,000", "1.234", "abc", ""] {
        let form = [
            ("name", "Fabric softener"),
            ("kind", "service"),
            ("price", bad),
        ];
        app.post(&list)
            .acting_as(&p.owner)
            .from(&list)
            .form(form)
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.price");
        app.patch(format!("/items/{}", p.wash.id))
            .acting_as(&p.owner)
            .from(&list)
            .form([("price", bad)])
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.price");
    }
    assert_eq!(count("catalogue_items").await, items);
    assert_eq!(count("item_prices").await, prices);

    // A good one is added; its name is then taken.
    let form = [
        ("name", "Fabric softener"),
        ("kind", "service"),
        ("price", "12.5"),
    ];
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form(form)
        .await
        .assert_redirect_to(&list);
    assert!(
        on_sale(&p)
            .await
            .contains(&("Fabric softener".into(), 1_250))
    );
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .has("errors.name");
}

#[laravel::test]
async fn f003_currency_is_locked_once_the_shop_has_a_sale(app: Application) {
    let p = pos().await;
    let settings = p.path("/settings");
    let gap = p.shop.gap_threshold_s.to_string();
    let save = async |currency: &str| {
        let form = [
            ("name", p.shop.name.as_str()),
            ("time_zone", p.shop.time_zone.as_str()),
            ("gap_threshold_s", gap.as_str()),
            ("currency", currency),
        ];
        app.patch(format!("/shops/{}", p.shop.id))
            .acting_as(&p.owner)
            .from(&settings)
            .form(form)
            .follow_redirects()
            .await
            .assert_inertia()
    };
    let currency = async || {
        app::models::Shop::find(p.shop.id)
            .await
            .unwrap()
            .unwrap()
            .currency
    };

    save("USD").await.missing("errors.currency");
    assert_eq!(currency().await, "USD");
    save("PH").await.has("errors.currency");

    past_sale(&p, &p.wash, 6_000).await;
    save("PHP")
        .await
        .equals("errors._code", "currency_locked")
        .has("errors.currency");
    assert_eq!(currency().await, "USD");
    // Saving the other settings with the same currency still works.
    save("USD").await.missing("errors.currency");
}
