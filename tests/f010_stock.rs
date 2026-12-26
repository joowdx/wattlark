//! US3 stock follows sales and voids (AS3-1 to AS3-4, SC-003, SC-006 stock half): `sold` and
//! `voided_back` entries land in the same transaction as the sale and the approval.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{
    AuditAction, AuditEntity, AuditEntry, ChainStatus, NewAuditEntry, StockEntry, StockType,
    VoidRequest,
};
use app::services::stock_ledger;
use common::f003::count;
use common::{Kit, kit, refused, sign_in, stored};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn selling(app: &Application, kit: &Kit) -> String {
    let token = sign_in(app, "ana").await;
    stored(
        app,
        &token,
        "shift_open",
        json!({ "opening_float_minor": 0 }),
    )
    .await;
    audit_opening(kit).await;
    token
}

fn products(kit: &Kit, key: &str, quantity: i64) -> Value {
    json!({
        "submit_key": key, "payment": "cash",
        "lines": [
            { "item_id": kit.product.id, "quantity": quantity, "shown_minor": 1_500 },
            { "item_id": kit.service.id, "quantity": 1, "shown_minor": 25_000 },
            { "item_id": kit.pos.wash.id, "quantity": 1,
              "shown_minor": 6_000 },
        ],
    })
}

async fn on_hand(kit: &Kit) -> i64 {
    StockEntry::on_hand(kit.product.id).await.unwrap()
}

async fn approve_void(app: &Application, kit: &Kit, token: &str, sale: &str) {
    stored(
        app,
        token,
        "void_request",
        json!({ "sale": { "id": sale }, "reason": "wrong" }),
    )
    .await;
    let request = VoidRequest::query().first().await.unwrap().unwrap();
    assert_eq!(on_hand(kit).await, 22, "a pending void leaves stock alone");
    app.post(format!("/voids/{}/decision", request.id))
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
    let response = stored(
        &app,
        &token,
        "sale",
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await;
    let key = kit.product.id.to_string();
    assert_eq!(response["on_hand"][&key], 22);
    assert_eq!(response["on_hand"].as_object().unwrap().len(), 1);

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
        response["id"].as_str().unwrap()
    );
    assert_eq!(sold[0].phone_id, Some(kit.phone.id));
    assert_eq!(mismatch().await, None);
}

#[laravel::test]
async fn f010_as3_2_an_approved_void_puts_the_units_back(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let sale = stored(
        &app,
        &token,
        "sale",
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await;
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
async fn f010_as3_3_a_sale_takes_no_more_than_is_on_hand(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let more = products(&kit, "sale-0001-0001-0001", 25);
    let body = refused(&app, &token, "sale", more, "out_of_stock").await;
    let said = format!("Only 24 {} left.", kit.product.name);
    assert_eq!(body["errors"]["lines.0.item_id"], json!([said]));
    assert_eq!((count("sales").await, on_hand(&kit).await), (0, 24));

    let mut twice = products(&kit, "sale-0002-0002-0002", 24);
    let again = json!({ "item_id": kit.product.id, "quantity": 1, "shown_minor": 1_500 });
    twice["lines"].as_array_mut().unwrap().push(again);
    refused(&app, &token, "sale", twice, "out_of_stock").await;
    assert_eq!((count("sales").await, on_hand(&kit).await), (0, 24));

    let last = products(&kit, "sale-0003-0003-0003", 24);
    stored(&app, &token, "sale", last).await;
    assert_eq!(on_hand(&kit).await, 0);
    let none = products(&kit, "sale-0004-0004-0004", 1);
    let body = refused(&app, &token, "sale", none, "out_of_stock").await;
    let said = format!("No {} left.", kit.product.name);
    assert_eq!(body["errors"]["lines.0.item_id"], json!([said]));
}

#[laravel::test]
async fn f010_as3_4_a_retried_sale_adds_no_second_entry(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    for _ in 0..2 {
        stored(
            &app,
            &token,
            "sale",
            products(&kit, "sale-0001-0001-0001", 2),
        )
        .await;
    }
    assert_eq!(on_hand(&kit).await, 22);
}

#[laravel::test]
async fn f010_sc003_a_direct_edit_to_a_stock_row_is_reported(app: Application) {
    let kit = kit().await;
    let token = selling(&app, &kit).await;
    let sale = stored(
        &app,
        &token,
        "sale",
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await;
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
    let sale = stored(
        &app,
        &token,
        "sale",
        products(&kit, "sale-0001-0001-0001", 2),
    )
    .await;
    stored(
        &app,
        &token,
        "void_request",
        json!({ "sale": { "id": sale["id"] }, "reason": "wrong" }),
    )
    .await;
    let request = VoidRequest::query().first().await.unwrap().unwrap();
    app.post(format!("/voids/{}/decision", request.id))
        .acting_as(&kit.pos.owner)
        .form([("outcome", "reject")])
        .await
        .assert_redirect();
    assert_eq!(on_hand(&kit).await, 22);
    assert_eq!(mismatch().await, None);
}
