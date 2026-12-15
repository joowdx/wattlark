//! US3 stock follows sales and voids (AS3-1 to AS3-4, SC-003, SC-006 stock half): `sold` and
//! `voided_back` entries land in the same transaction as the sale and the approval.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{
    AuditAction, AuditEntity, AuditEntry, ChainStatus, NewAuditEntry, StockEntry, StockType,
    VoidRequest,
};
use app::services::stock_ledger;
use common::{Kit, api_post, kit, sign_in};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn selling(app: &Application, kit: &Kit) -> String {
    let token = sign_in(app, "ana").await;
    api_post(app, "/shifts", &token, json!({ "float_minor": 0 }))
        .await
        .assert_status(201);
    audit_opening(kit).await;
    token
}

fn products(kit: &Kit, key: &str, quantity: i64) -> Value {
    json!({
        "submit_key": key, "payment": "cash",
        "lines": [
            { "item_id": kit.product.id, "quantity": quantity, "shown_minor": 1_500 },
            { "item_id": kit.service.id, "quantity": 1, "shown_minor": 25_000 },
            { "item_id": kit.pos.wash.id, "quantity": 1, "machine_id": kit.pos.washer.id,
              "shown_minor": 6_000 },
        ],
    })
}

async fn on_hand(kit: &Kit) -> i64 {
    StockEntry::on_hand(kit.product.id).await.unwrap()
}

async fn approve_void(app: &Application, kit: &Kit, token: &str, sale: &str) {
    api_post(
        app,
        &format!("/sales/{sale}/void-requests"),
        token,
        json!({ "reason": "wrong" }),
    )
    .await
    .assert_status(201);
    let request = VoidRequest::query().first().await.unwrap().unwrap();
    assert_eq!(on_hand(kit).await, 22, "a pending void leaves stock alone");
    app.post(format!("/void-requests/{}/decision", request.id))
        .acting_as(&kit.pos.owner)
        .form([("outcome", "approve")])
        .await
        .assert_redirect();
}

/// The fixture's opening stock comes from a factory; give it the entry the app would write.
async fn audit_opening(kit: &Kit) {
    let row = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::Opening))
        .first()
        .await
        .unwrap()
        .unwrap();
    AuditEntry::append(NewAuditEntry {
        actor: Some(kit.pos.owner.id),
        shop: Some(row.shop_id),
        entity: AuditEntity::Stock,
        entity_id: row.id,
        action: AuditAction::Opening,
        data: stock_ledger::stock_data(&row),
    })
    .await
    .unwrap();
}

async fn mismatch() -> Option<ChainStatus> {
    stock_ledger::check().await.unwrap()
}

#[laravel::test]
async fn f010_as3_1_a_product_line_takes_stock_off_the_shelf(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let response = api_post(
        &app,
        "/sales",
        &token,
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await;
    response.assert_status(201);
    let key = kit.product.id.to_string();
    assert_eq!(response.json()["on_hand"][&key], 22);
    assert_eq!(response.json()["on_hand"].as_object().unwrap().len(), 1);

    let sold = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::Sold))
        .get()
        .await
        .unwrap();
    assert_eq!(
        sold.len(),
        1,
        "service and machine lines move no stock (AS3-4)"
    );
    assert_eq!(sold[0].delta, -2);
    assert_eq!(
        sold[0].sale_id.unwrap().to_string(),
        response.json()["id"].as_str().unwrap()
    );
    assert_eq!(sold[0].phone_id, Some(kit.phone.id));
    assert_eq!(mismatch().await, None);
}

#[laravel::test]
async fn f010_as3_2_an_approved_void_puts_the_units_back(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let sale = api_post(
        &app,
        "/sales",
        &token,
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await
    .json();
    approve_void(&app, &kit, &token, sale["id"].as_str().unwrap()).await;

    assert_eq!(on_hand(&kit).await, 24);
    let back = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::VoidedBack))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(back.delta, 2);
    assert!(back.void_decision_id.is_some());
    assert_eq!(mismatch().await, None);
}

#[laravel::test]
async fn f010_as3_3_a_sale_may_take_stock_below_zero(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let response = api_post(
        &app,
        "/sales",
        &token,
        products(&kit, "sale-0001-0001-0001", 30),
    )
    .await;
    response.assert_status(201);
    assert_eq!(on_hand(&kit).await, -6);

    let catalogue = common::api_get(&app, "/catalogue", &token).await.json();
    let product = catalogue["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == json!(kit.product.id))
        .cloned()
        .unwrap();
    assert_eq!(product["below_zero"], true);
}

#[laravel::test]
async fn f010_as3_4_a_retried_sale_adds_no_second_entry(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    for status in [201, 200] {
        api_post(
            &app,
            "/sales",
            &token,
            products(&kit, "sale-0001-0001-0001", 2),
        )
        .await
        .assert_status(status);
    }
    assert_eq!(on_hand(&kit).await, 22);
}

#[laravel::test]
async fn f010_sc003_a_direct_edit_to_a_stock_row_is_reported(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let sale = api_post(
        &app,
        "/sales",
        &token,
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await
    .json();
    let id = sale["id"].as_str().unwrap();
    for sql in [
        "DROP TRIGGER stock_entries_no_update".to_owned(),
        format!("UPDATE stock_entries SET delta = -1 WHERE sale_id = '{id}'"),
    ] {
        db::default_connection()
            .unwrap()
            .query(db::sqlx::AssertSqlSafe(sql))
            .update()
            .await
            .unwrap();
    }
    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(id.parse::<laravel::str::Uuid>().unwrap()))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        mismatch().await,
        Some(ChainStatus::Broken {
            first_bad_id: entry.id
        })
    );
}

#[laravel::test]
async fn f010_sc006_a_rejected_void_moves_no_stock(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let sale = api_post(
        &app,
        "/sales",
        &token,
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await
    .json();
    let path = format!("/sales/{}/void-requests", sale["id"].as_str().unwrap());
    api_post(&app, &path, &token, json!({ "reason": "wrong" }))
        .await
        .assert_status(201);
    let request = VoidRequest::query().first().await.unwrap().unwrap();
    app.post(format!("/void-requests/{}/decision", request.id))
        .acting_as(&kit.pos.owner)
        .form([("outcome", "reject")])
        .await
        .assert_redirect();
    assert_eq!(on_hand(&kit).await, 22);
    assert_eq!(mismatch().await, None);
}
