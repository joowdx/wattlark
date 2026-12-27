//! 027 US5: what was used, apart from what was sold and written off.

use crate::f027_common;

use app::models::StockType;
use app::services::stock_reports::StockReport;
use f027_common::*;
use laravel::testing::prelude::*;

/// The rows of Ariel's page in the stock, the newest first.
async fn entries(app: &Application, s: &Store, range: &str) -> Vec<Value> {
    let path = format!("/items/{}/stock{range}", s.ariel.id);
    let page = app.get(&path).acting_as(&s.kit.pos.owner).await;
    let page = page.assert_inertia();
    page.prop("entries").unwrap().as_array().unwrap().clone()
}

fn row<'a>(rows: &'a [Value], kind: &str) -> &'a Value {
    let mut rows = rows.iter();
    rows.find(|row| row["entry"]["type"] == kind).unwrap()
}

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
    assert_eq!(report["missing"], 1);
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

/// Whatever the days, what was used is told by service and all changes add up.
#[laravel::test]
async fn f027_as5_1_any_range_adds_up(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.saved(&app, &s.shoes, json!({ "uses": [uses(&s.ariel, 2)] }))
        .await;
    s.used_since_the_start().await;
    let mut seed = 27_u64;
    let mut dice = |sides: i64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((seed >> 33) % sides as u64) as i64
    };
    for seq in 2..14 {
        let lines = match dice(3) {
            0 => vec![s.a_wash(1 + dice(2)), s.ariel_alone(1)],
            1 => vec![line(&s.shoes, 1, 20_000, &[]), s.a_wash(1)],
            _ => vec![s.ariel_alone(1)],
        };
        let sale = s.waited(seq, 2 * seq, &lines);
        assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    }
    let sale = s.sells(&app, &[s.a_wash(2)]).await;
    s.void(&app, &sale, "approve").await;
    s.stock(&app, "count", &s.ariel, 3).await;

    let report = |from, to| StockReport::new(&s.ariel, from, to);
    for _ in 0..40 {
        let mut at = [dice(50), dice(50), dice(50)].map(|minute| s.from + minute * MINUTE);
        at.sort_unstable();
        let first = report(Some(at[0]), Some(at[1])).await.unwrap();
        let next = report(Some(at[1]), Some(at[2])).await.unwrap();
        assert_eq!(first.closing, next.opening);
        for report in [first, next, report(Some(at[2]), None).await.unwrap()] {
            let changes: i64 = report.by_type.values().sum();
            assert_eq!(report.closing, report.opening + changes);
            let by_item = report.used();
            let used: i64 = by_item.values().map(|of| of.units).sum();
            let all = report.by_type.get(&StockType::Used).copied();
            assert_eq!(used, -all.unwrap_or(0));
        }
    }
    let all = report(None, None).await.unwrap();
    assert_eq!(all.closing, on_hand(&s.ariel).await);
    assert_eq!(all.used()[&s.wash().id].put_back, 2);
}

/// The range has the void, and the sale is of a day before.
#[laravel::test]
async fn f027_as5_2_a_void_of_an_older_sale_still_names_its_service(app: Application) {
    let s = store_now(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(2)]).await;
    s.void(&app, &sale, "approve").await;
    let all = StockReport::new(&s.ariel, None, None).await.unwrap();
    let back = all.entries.last().unwrap();
    let after = all
        .entries
        .iter()
        .map(|e| e.ts_ms)
        .filter(|ts| *ts < back.ts_ms);
    let from = after.max().unwrap() + 1;
    let late = StockReport::new(&s.ariel, Some(from), None).await.unwrap();
    assert_eq!(late.entries.len(), 1);
    let used = late.used()[&s.wash().id];
    assert_eq!((used.units, used.put_back), (0, 2));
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

/// The page that has the sale is beside the entry, as on Payments.
#[laravel::test]
async fn f027_as5_3_an_entry_leads_to_its_sale(app: Application) {
    let s = store_now(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(1)]).await;
    s.stock(&app, "write_off", &s.ariel, 2).await;
    let rows = entries(&app, &s, "").await;
    let payments = owner_page(&app, &s.kit, "payments/taken")
        .await
        .assert_inertia();
    let paid = &payments.prop("payments.data").unwrap()[0]["sale_url"];
    assert!(paid.is_string());
    assert_eq!(row(&rows, "used")["sale_url"], *paid);
    assert_eq!(row(&rows, "write_off")["sale_url"], Value::Null);
}

#[laravel::test]
async fn f027_as5_3_what_a_void_puts_back_names_what_had_used_it(app: Application) {
    let s = store_now(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(2), s.ariel_alone(1)]).await;
    s.void(&app, &sale, "approve").await;
    let rows = entries(&app, &s, "").await;
    let backs: Vec<&Value> = rows
        .iter()
        .map(|row| &row["entry"])
        .filter(|entry| entry["type"] == "voided_back")
        .collect();
    let of = |units: i64| *backs.iter().find(|e| e["delta"] == units).unwrap();
    assert_eq!(of(2)["used_by_id"], json!(s.wash().id));
    assert_eq!(of(2)["used_by_name"], "Wash");
    assert_eq!(of(1)["used_by_id"], Value::Null);
    assert_eq!(of(1)["used_by_name"], Value::Null);
    // The table has them only on what was used.
    assert!(moved(&s.ariel).await.contains(&put_back(2)));
}

/// What was used and sold are apart on the sale too, for the owner.
#[laravel::test]
async fn f027_as5_3_the_sale_says_what_it_used(app: Application) {
    let s = store_now(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(2)]).await;
    s.sells(&app, &[s.ariel_alone(1)]).await;
    let path = format!("/shifts/{}", one("SELECT id FROM shifts").await);
    let page = app.get(&path).acting_as(&s.kit.pos.owner).await;
    let page = page.assert_inertia();
    let sales = page.prop("sales").unwrap().as_array().unwrap();
    let used = |total: i64| {
        let mut sales = sales.iter();
        &sales.find(|s| s["total"]["minor"] == total).unwrap()["used"]
    };
    let ariel = json!([{
        "product_id": s.ariel.id, "name": "Ariel", "icon": s.ariel.icon,
        "colour": s.ariel.colour, "unit": "sachet", "units": 2, "by": "Wash",
    }]);
    assert_eq!((used(12_000), used(1_500)), (&ariel, &json!([])));
    let own = api_get(&app, "/shifts/current", &s.ana.token).await;
    assert!(!own.text().contains("\"used\""));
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
    let page = s.stock_page(&app, &s.cleaner).await;
    assert_eq!(page.prop("item").unwrap()["sold"], "not_sold");
    let report = page.prop("report").unwrap();
    assert_eq!(
        (&report["missing"], &report["missing_value"]),
        (&json!(100), &Value::Null)
    );
    assert_eq!(report["surplus_value"], Value::Null);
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
