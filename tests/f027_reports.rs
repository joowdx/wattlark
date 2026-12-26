//! 027 US5: what was used, apart from what was sold and written off.
//!
//! Not run yet: written before 024 and 025 were in this branch.

mod f027_common;

use f027_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f027_as5_1_used_is_apart_and_the_range_adds_up(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(5), s.ariel_alone(3)]).await;
    s.stock(&app, "write_off", &s.ariel, 2).await;
    s.stock(&app, "count", &s.ariel, 13).await;
    let page = s.stock_page(&app, &s.ariel).await;
    let report = page.prop("report").unwrap();
    let by = &report["by_type"];
    assert_eq!(
        [&by["used"], &by["sold"], &by["write_off"]],
        [&json!(-5), &json!(-3), &json!(-2)]
    );
    assert_eq!(report["shrinkage"]["missing"], 1);
    let changes: i64 = by
        .as_object()
        .unwrap()
        .values()
        .filter_map(Value::as_i64)
        .sum();
    let ends = |key: &str| report[key].as_i64().unwrap();
    assert_eq!(ends("closing"), ends("opening") + changes);
    assert_eq!(ends("closing"), 13);
}

#[laravel::test]
async fn f027_as5_2_how_much_each_service_used(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.saved(&app, &s.shoes, json!({ "uses": [uses(&s.ariel, 2)] }))
        .await;
    s.sells(&app, &[s.a_wash(3), line(&s.shoes, 1, 20_000, &[])])
        .await;
    let sale = s.sells(&app, &[s.a_wash(1)]).await;
    s.void(&app, &sale, "approve").await;
    let page = s.stock_page(&app, &s.ariel).await;
    let used = page.prop("used").unwrap().as_array().unwrap();
    let of = |name: &str| used.iter().find(|u| u["name"] == name).unwrap();
    assert_eq!(
        (&of("Wash")["units"], &of("Wash")["put_back"]),
        (&json!(4), &json!(1))
    );
    assert_eq!(of("Shoe Cleaning")["units"], 2);
}

#[laravel::test]
async fn f027_as5_3_the_entry_names_the_sale_and_the_item(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(1)]).await;
    let page = s.stock_page(&app, &s.ariel).await;
    let entry = &page.prop("entries").unwrap()[0]["entry"];
    assert_eq!(entry["type"], "used");
    assert_eq!(entry["used_by_name"], "Wash");
    assert_eq!(entry["sale_id"], sale["id"]);
}

#[laravel::test]
async fn f027_as5_4_item_totals_have_nothing_that_was_used(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(2)]).await;
    let page = owner_page(&app, &s.kit, "items").await.assert_inertia();
    let rows = page.prop("rows").unwrap().as_array().unwrap();
    assert!(rows.iter().all(|r| r["item_id"] != json!(s.ariel.id)));
    assert_eq!(page.prop("total").unwrap()["minor"], 12_000);
}

#[laravel::test]
async fn f027_as5_5_a_difference_of_what_is_not_sold_has_no_value(app: Application) {
    let s = store(&app).await;
    s.not_sold(&app).await;
    s.stock(&app, "count", &s.cleaner, 5_400).await;
    let page = owner_page(&app, &s.kit, "stock").await.assert_inertia();
    let rows = page.prop("rows").unwrap().as_array().unwrap();
    let cleaner = rows.iter().find(|r| r["item"]["id"] == json!(s.cleaner.id));
    let cleaner = cleaner.unwrap();
    assert_eq!(cleaner["missing"], 100);
    assert_eq!(cleaner["missing_value"], Value::Null);
}

#[laravel::test]
async fn f027_sc006_a_changed_amount_leaves_what_was_recorded(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let full = s.full().await;
    s.sells(&app, &[s.fulls(&full, 2, &s.surf), s.a_wash(1)])
        .await;
    let kept = || async {
        one("SELECT group_concat(kept, char(10)) FROM (
             SELECT json_array(id, item_id, delta, sale_id, used_by_id, used_by_name) AS kept
             FROM stock_entries
             UNION ALL SELECT json_array(id, total_minor) FROM sales ORDER BY 1)")
        .await
    };
    let before = kept().await;
    let without = json!([left_out(s.wash(), &s.ariel)]);
    s.saved(&app, &full, json!({ "left_out": without })).await;
    s.saved(&app, s.wash(), json!({ "uses": [uses(&s.ariel, 9)] }))
        .await;
    s.saved(&app, s.wash(), json!({ "uses": [], "name": "Cold wash" }))
        .await;
    assert_eq!(kept().await, before);
}
