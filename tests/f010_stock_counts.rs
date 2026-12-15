//! US5 writing off and counting stock (AS5-1 to AS5-4, SC-002): a count stores what was expected,
//! what was counted and the variance, and sets units on hand.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{StockEntry, StockType};
use common::{Kit, api_post, kit, sign_in};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn write_off(kit: &Kit, key: &str, reason: &str, note: Option<&str>) -> Value {
    json!({
        "submit_key": key, "type": "write_off",
        "entries": [{ "item_id": kit.product.id, "quantity": 1, "reason": reason, "note": note }],
    })
}

fn count(kit: &Kit, key: &str, counted: i64) -> Value {
    json!({
        "submit_key": key, "type": "count",
        "entries": [{ "item_id": kit.product.id, "counted": counted }],
    })
}

#[laravel::test]
async fn f010_as5_1_a_write_off_needs_a_reason_and_other_needs_a_note(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let missing = json!({
        "submit_key": "stock-0001-0001-01", "type": "write_off",
        "entries": [{ "item_id": kit.product.id, "quantity": 1 }],
    });
    api_post(&app, "/stock-entries", &token, missing)
        .await
        .assert_status(422);
    api_post(
        &app,
        "/stock-entries",
        &token,
        write_off(&kit, "stock-0001-0001-02", "other", None),
    )
    .await
    .assert_status(422);
    let stored = api_post(
        &app,
        "/stock-entries",
        &token,
        write_off(&kit, "stock-0001-0001-03", "damaged", None),
    )
    .await;
    stored.assert_status(201);
    assert_eq!(stored.json()["entries"][0]["delta"], -1);
    assert_eq!(stored.json()["entries"][0]["reason"], "damaged");
    api_post(
        &app,
        "/stock-entries",
        &token,
        write_off(&kit, "stock-0001-0001-04", "other", Some("Spilled")),
    )
    .await
    .assert_status(201);
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 22);
}

#[laravel::test]
async fn f010_as5_2_a_count_records_the_variance_and_sets_on_hand(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    api_post(
        &app,
        "/stock-entries",
        &token,
        write_off(&kit, "stock-0001-0001-01", "expired", None),
    )
    .await
    .assert_status(201);
    let response = api_post(
        &app,
        "/stock-entries",
        &token,
        count(&kit, "stock-0001-0001-02", 21),
    )
    .await;
    response.assert_status(201);
    let entry = &response.json()["entries"][0];
    assert_eq!(entry["expected"], 23);
    assert_eq!(entry["counted"], 21);
    assert_eq!(entry["delta"], -2);
    assert_eq!(response.json()["on_hand"][kit.product.id.to_string()], 21);

    let list = common::api_get(&app, "/stock", &token).await.json();
    assert!(list["items"][0]["last_count_ms"].is_i64());
}

#[laravel::test]
async fn f010_as5_4_a_count_with_no_variance_is_still_stored(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    api_post(
        &app,
        "/stock-entries",
        &token,
        count(&kit, "stock-0001-0001-01", 24),
    )
    .await
    .assert_status(201);
    let entry = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::Count))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (entry.delta, entry.counted, entry.expected),
        (0, Some(24), Some(24))
    );
    api_post(
        &app,
        "/stock-entries",
        &token,
        count(&kit, "stock-0001-0001-02", -1),
    )
    .await
    .assert_status(422);
}

#[laravel::test]
async fn f010_sc002_shrinkage_shows_as_count_variance(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    api_post(
        &app,
        "/stock-entries",
        &token,
        write_off(&kit, "stock-0001-0001-01", "damaged", None),
    )
    .await
    .assert_status(201);
    let response = api_post(
        &app,
        "/stock-entries",
        &token,
        count(&kit, "stock-0001-0001-02", 19),
    )
    .await;
    assert_eq!(response.json()["entries"][0]["delta"], -4);
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 19);
}

#[laravel::test]
async fn f010_as5_3_the_owner_counts_several_products_at_once(app: Application) {
    let kit = kit().await;
    let other = app::models::CatalogueItem::factory()
        .recycle(&kit.pos.shop)
        .product("bottle")
        .state(|i, _| i.name("Fabric softener"))
        .priced(9_000, kit.pos.owner.id)
        .create()
        .await
        .unwrap();
    app.post(format!("/shops/{}/stock-entries", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .form([
            ("submit_key", "stock-0001-0001-01"),
            ("type", "count"),
            ("entries[0][item_id]", kit.product.id.to_string().as_str()),
            ("entries[0][counted]", "20"),
            ("entries[1][item_id]", other.id.to_string().as_str()),
            ("entries[1][counted]", "3"),
        ])
        .await
        .assert_redirect();
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 20);
    assert_eq!(StockEntry::on_hand(other.id).await.unwrap(), 3);
}

#[laravel::test]
async fn f010_as5_3_closing_a_shift_never_asks_for_a_count(app: Application) {
    kit().await;
    let token = sign_in(&app, "ana").await;
    api_post(&app, "/shifts", &token, json!({ "float_minor": 0 }))
        .await
        .assert_status(201);
    api_post(
        &app,
        "/shifts/current/closing",
        &token,
        json!({ "counted_minor": 0 }),
    )
    .await
    .assert_status(200);
    assert_eq!(
        StockEntry::query()
            .filter(StockEntry::r#type.eq(StockType::Count))
            .count()
            .await
            .unwrap(),
        0
    );
}
