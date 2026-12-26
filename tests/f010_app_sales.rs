//! US1 selling from the app (AS1-1 to AS1-8, SC-006, SC-007): every write goes through the 003
//! actions and names the phone it came from.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{CatalogueItem, Machine, Sale, SaleLine, Shift, StockEntry, VoidRequest};
use app::services::AuditGate;
use common::{Kit, api_get, kit, record, refused, sign_in, stored};
use laravel::http::client;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const KEY: &str = "draft-0001-0001-0001";

async fn open(app: &Application, token: &str) -> Value {
    stored(
        app,
        token,
        "shift_open",
        json!({ "opening_float_minor": 50_000 }),
    )
    .await
}

fn every_kind(kit: &Kit, key: &str) -> Value {
    let p = &kit.pos;
    json!({
        "submit_key": key,
        "payment": "cash",
        "lines": [
            { "item_id": p.wash.id, "quantity": 1, "shown_minor": 6_000 },
            { "item_id": p.dry.id, "quantity": 1, "shown_minor": 5_000 },
            { "item_id": kit.product.id, "quantity": 2, "shown_minor": 1_500 },
            { "item_id": kit.service.id, "quantity": 1, "shown_minor": 25_000 },
        ],
    })
}

#[laravel::test]
async fn f010_as1_1_an_attendant_opens_a_shift_from_the_app(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let shift = open(&app, &token).await;
    assert_eq!(shift["opened_by"]["name"], "ana");
    assert_eq!(shift["float_minor"], 50_000);

    let stored = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    assert_eq!(stored.opened_phone_id, Some(kit.phone.id));
    let me = api_get(&app, "/me", &token).await;
    me.assert_json_path("open_shift.id", json!(stored.id));

    let ben = sign_in(&app, "ben").await;
    let refused = refused(
        &app,
        &ben,
        "shift_open",
        json!({ "opening_float_minor": 0 }),
        "shift_open",
    )
    .await;
    assert!(refused["message"].as_str().unwrap().contains("ana"));
}

#[laravel::test]
async fn f010_as1_2_a_sale_of_every_kind_is_a_003_sale_naming_the_phone(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;

    let response = stored(&app, &token, "sale", every_kind(&kit, KEY)).await;
    assert_eq!(response["total_minor"], json!(39_000));
    assert_eq!(response["state"], json!("recorded"));
    let sale = Sale::find_or_fail(
        response["id"]
            .as_str()
            .unwrap()
            .parse::<laravel::str::Uuid>()
            .unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(sale.phone_id, Some(kit.phone.id));
    assert_eq!(sale.recorded_by, kit.pos.ana.id);
    assert_eq!(sale.lines().await.unwrap().len(), 4);

    let current = api_get(&app, "/shifts/current", &token).await;
    current.assert_status(200);
    current.assert_json_path("sales.0.id", json!(sale.id));
}

#[laravel::test]
async fn f010_as1_3_a_wash_or_a_dry_needs_an_active_machine_only(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    let line = |item: &app::models::CatalogueItem, price: i64| {
        json!({ "submit_key": laravel::str::random(32), "payment": "cash",
                "lines": [{ "item_id": item.id, "quantity": 1, "shown_minor": price }] })
    };

    for (item, price) in [(&kit.pos.wash, 6_000), (&kit.pos.dry, 5_000)] {
        stored(&app, &token, "sale", line(item, price)).await;
    }
    update!(Machine::query().filter(Machine::shop_id.eq(kit.pos.shop.id)) { active: false })
        .await
        .unwrap();
    for (item, price) in [(&kit.pos.wash, 6_000), (&kit.pos.dry, 5_000)] {
        let response = refused(&app, &token, "sale", line(item, price), "invalid").await;
        assert!(response["errors"]["lines.0.item_id"].is_array());
    }
    for (item, price) in [(&kit.product, 1_500), (&kit.service, 25_000)] {
        stored(&app, &token, "sale", line(item, price)).await;
    }
}

#[laravel::test]
async fn f010_as1_4_the_catalogue_lists_kinds_machines_and_product_stock(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let body = api_get(&app, "/catalogue", &token).await.json();

    let item = |id| {
        body["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == json!(id))
            .cloned()
            .unwrap()
    };
    let product = item(kit.product.id);
    assert_eq!(product["kind"], "product");
    assert_eq!(product["on_hand"], 24);
    assert_eq!(product["unit"], "sachet");
    assert_eq!(product["below_zero"], false);
    assert!(product.get("low_stock").is_none(), "it has no level");
    let wash = item(kit.pos.wash.id);
    assert_eq!(wash["price_minor"], 6_000);
    assert!(wash.get("on_hand").is_none());
    let machines = body["machines"].as_array().unwrap();
    assert_eq!(machines.len(), 2);
}

/// The app marks a product low by its own count while it is offline.
#[laravel::test]
async fn f010_as2_4_the_app_is_told_the_level_at_which_a_product_is_low(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let product = CatalogueItem::query().filter(CatalogueItem::id.eq(kit.product.id));
    laravel::model::update!(product { low_stock: Some(5) })
        .await
        .unwrap();

    for path in ["/catalogue", "/stock"] {
        let body = api_get(&app, path, &token).await.json();
        let items = body["items"].as_array().unwrap();
        let product = items.iter().find(|i| i["id"] == json!(kit.product.id));
        assert_eq!(product.unwrap()["low_stock"], 5, "{path}");
    }
}

#[laravel::test]
async fn f010_as1_5_the_same_submit_key_stores_one_sale(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;

    let first = stored(&app, &token, "sale", every_kind(&kit, KEY)).await;
    let again = stored(&app, &token, "sale", every_kind(&kit, KEY)).await;
    assert_eq!(first["id"], again["id"]);
    assert_eq!(Sale::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f010_a_stale_price_is_refused_price_changed(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    let mut body = every_kind(&kit, KEY);
    body["lines"][2]["shown_minor"] = json!(1_000);

    let response = refused(&app, &token, "sale", body, "price_changed").await;
    assert!(response["errors"].get("_code").is_none());
}

#[laravel::test]
async fn f010_selling_without_an_own_open_shift_is_refused(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    refused(&app, &token, "sale", every_kind(&kit, KEY), "no_open_shift").await;
    api_get(&app, "/shifts/current", &token)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn f010_as1_7_closing_from_the_app_ends_the_session(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    stored(&app, &token, "sale", every_kind(&kit, KEY)).await;

    let closing = stored(
        &app,
        &token,
        "shift_close",
        json!({ "counted_minor": 89_000 }),
    )
    .await;
    assert_eq!(closing["summary"]["expected_minor"], json!(89_000));
    assert_eq!(closing["summary"]["difference_minor"], json!(0));
    let shift = Shift::query().first().await.unwrap().unwrap();
    assert_eq!(shift.closed_phone_id, Some(kit.phone.id));

    let after = api_get(&app, "/me", &token).await;
    after.assert_status(401);
    after.assert_json_path("code", json!("shift_closed"));
}

#[laravel::test]
async fn f010_as1_8_a_void_request_from_the_app(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    let sale = stored(&app, &token, "sale", every_kind(&kit, KEY)).await;

    stored(
        &app,
        &token,
        "void_request",
        json!({ "sale": { "id": sale["id"] }, "reason": "wrong machine" }),
    )
    .await;
    let request = VoidRequest::query().first().await.unwrap().unwrap();
    assert_eq!(request.phone_id, Some(kit.phone.id));
    refused(
        &app,
        &token,
        "void_request",
        json!({ "sale": { "id": sale["id"] }, "reason": "again" }),
        "void_live",
    )
    .await;

    let current = api_get(&app, "/shifts/current", &token).await;
    current.assert_json_path("sales.0.state", json!("void_pending"));
}

#[laravel::test]
async fn f010_sc006_another_attendants_sale_is_out_of_reach(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    open(&app, &ana).await;
    let sale = stored(&app, &ana, "sale", every_kind(&kit, KEY)).await;

    let ben = sign_in(&app, "ben").await;
    refused(
        &app,
        &ben,
        "void_request",
        json!({ "sale": { "id": sale["id"] }, "reason": "not mine" }),
        "not_found",
    )
    .await;
    api_get(&app, "/shifts/current", &ben)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn f010_sc007_the_whole_shift_works_with_no_outside_network(app: Application) {
    let http = client::fake().with("*", client::failed_connection());
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    api_get(&app, "/catalogue", &token).await.assert_status(200);
    stored(&app, &token, "sale", every_kind(&kit, KEY)).await;
    stored(
        &app,
        &token,
        "shift_close",
        json!({ "counted_minor": 89_000 }),
    )
    .await;
    assert_eq!(SaleLine::query().count().await.unwrap(), 4);
    http.assert_sent_count(0);
}

#[laravel::test]
async fn f010_recording_stops_while_history_is_broken(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    app.swap(AuditGate::new(false));
    stopped(
        &app,
        &token,
        "shift_open",
        json!({ "opening_float_minor": 0 }),
    )
    .await;

    app.swap(AuditGate::new(true));
    open(&app, &token).await;
    let sale = stored(&app, &token, "sale", every_kind(&kit, KEY)).await;
    let void = json!({ "sale": { "id": sale["id"] }, "reason": "wrong item" });
    let stock = StockEntry::query().count().await.unwrap();

    app.swap(AuditGate::new(false));
    let second = every_kind(&kit, "draft-0002-0002-0002");
    stopped(&app, &token, "sale", second).await;
    stopped(&app, &token, "void_request", void).await;
    let delivery = json!({
        "submit_key": "stock-0001-0001-0001",
        "type": "stock_in",
        "lines": [{ "item_id": kit.product.id, "quantity": 48 }],
    });
    stopped(&app, &token, "stock", delivery).await;
    let closing = json!({ "counted_minor": 0 });
    stopped(&app, &token, "shift_close", closing).await;

    assert_eq!(Sale::query().count().await.unwrap(), 1);
    assert_eq!(VoidRequest::query().count().await.unwrap(), 0);
    assert_eq!(StockEntry::query().count().await.unwrap(), stock);
    let shift = Shift::open_in(kit.pos.shop.id).await.unwrap();
    assert!(shift.is_some(), "the shift stays open");
    api_get(&app, "/catalogue", &token).await.assert_status(200);
}

async fn stopped(app: &Application, token: &str, kind: &str, data: Value) {
    let response = record(app, token, kind, data).await;
    response.assert_status(503);
    response.assert_json_path("code", json!("audit_broken"));
}
