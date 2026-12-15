//! US6 the owner reviews stock (AS6-1 to AS6-4, SC-004, SC-008): a list with flags and the units
//! missing or found over a range, and one product's movements with every entry.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::StockEntry;
use common::{Kit, api_post, kit, sign_in};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn entries(kit: &Kit, key: &str, kind: &str, line: Value) -> Value {
    let mut line = line;
    line["item_id"] = json!(kit.product.id);
    json!({ "submit_key": key, "type": kind, "entries": [line] })
}

/// 24 opening, +6 in, −1 written off, a count of 25 (−4 missing), then a count of 27 (+2 found).
async fn a_week(app: &Application, kit: &Kit) {
    let token = sign_in(app, "ana").await;
    for (key, kind, line) in [
        ("stock-0001-0001-01", "stock_in", json!({ "quantity": 6 })),
        (
            "stock-0001-0001-02",
            "write_off",
            json!({ "quantity": 1, "reason": "damaged" }),
        ),
        ("stock-0001-0001-03", "count", json!({ "counted": 25 })),
        ("stock-0001-0001-04", "count", json!({ "counted": 27 })),
    ] {
        api_post(app, "/stock-entries", &token, entries(kit, key, kind, line))
            .await
            .assert_status(201);
    }
}

#[laravel::test]
async fn f010_as6_1_the_stock_list_shows_flags_and_the_last_count(app: Application) {
    let kit = kit().await;
    a_week(&app, &kit).await;
    app.get(format!("/shops/{}/stock", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .component("Stock/Index")
        .equals("rows.0.item.name", "Detergent sachet")
        .equals("rows.0.item.on_hand", 27)
        .equals("rows.0.item.below_zero", false)
        .has("rows.0.item.last_count_ms");
}

#[laravel::test]
async fn f010_as6_3_missing_and_surplus_carry_their_value(app: Application) {
    let kit = kit().await;
    a_week(&app, &kit).await;
    app.get(format!("/shops/{}/stock", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("rows.0.missing", 4)
        .equals("rows.0.missing_value.minor", 6_000)
        .equals("rows.0.surplus", 2)
        .equals("rows.0.surplus_value.minor", 3_000);
}

#[laravel::test]
async fn f010_as6_2_one_product_over_a_range(app: Application) {
    let kit = kit().await;
    a_week(&app, &kit).await;
    let page = app
        .get(format!("/items/{}/stock", kit.product.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let report = page.prop("report").unwrap().clone();
    let entries = page.prop("entries").unwrap().as_array().unwrap().clone();
    let deltas: i64 = report["by_type"]
        .as_object()
        .unwrap()
        .values()
        .map(|v| v.as_i64().unwrap())
        .sum();
    assert_eq!(
        report["closing"],
        json!(report["opening"].as_i64().unwrap() + deltas)
    );
    assert_eq!(report["closing"], 27);
    assert_eq!(report["by_type"]["stock_in"], 6);
    assert_eq!(
        entries.len(),
        5,
        "opening, stock in, write-off and two counts"
    );
    assert_eq!(entries[0]["entry"]["type"], "count", "newest first");
    assert_eq!(entries[0]["recorded_by"], "ana");

    let tomorrow = "2099-01-01";
    app.get(format!("/items/{}/stock?from={tomorrow}", kit.product.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("report.opening", 27)
        .equals("report.closing", 27)
        .equals("entries", json!([]));
}

#[laravel::test]
async fn f010_sc008_missing_units_per_week_need_no_sums(app: Application) {
    let kit = kit().await;
    a_week(&app, &kit).await;
    let page = app
        .get(format!("/items/{}/stock", kit.product.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    assert_eq!(page.prop("report").unwrap()["missing"], 4);
}

#[laravel::test]
async fn f010_sc004_no_route_changes_or_deletes_a_stock_entry(app: Application) {
    let kit = kit().await;
    let entry = StockEntry::query().first().await.unwrap().unwrap();
    let path = format!("/stock-entries/{}", entry.id);
    let token = sign_in(&app, "ana").await;
    for status in [
        app.patch(&path)
            .acting_as(&kit.pos.owner)
            .form([("delta", "1")])
            .await
            .status(),
        app.delete(&path).acting_as(&kit.pos.owner).await.status(),
        app.patch(format!("/api/attendant/v1{path}"))
            .header("x-wattlark-app", common::APP)
            .token(&token)
            .json(json!({ "delta": 1 }))
            .await
            .status(),
        app.delete(format!("/api/attendant/v1{path}"))
            .header("x-wattlark-app", common::APP)
            .token(&token)
            .await
            .status(),
    ] {
        assert!(matches!(status.as_u16(), 404 | 405), "got {status}");
    }
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 24);
}

#[laravel::test]
async fn f010_as6_1_the_sales_badge_counts_low_products(app: Application) {
    let kit = kit().await;
    let alerts = |n: i64| {
        let app = &app;
        let kit = &kit;
        async move {
            app.get(format!("/shops/{}/stock", kit.pos.shop.id))
                .acting_as(&kit.pos.owner)
                .await
                .assert_inertia()
                .equals("stockAlerts", json!(n));
        }
    };
    alerts(0).await;

    let token = sign_in(&app, "ana").await;
    let line = json!({ "quantity": 30, "reason": "damaged" });
    let body = entries(&kit, "stock-0001-0002-01", "write_off", line);
    api_post(&app, "/stock-entries", &token, body)
        .await
        .assert_status(201);
    alerts(1).await;
}
