//! US1 selling from the app (AS1-1 to AS1-8, SC-006, SC-007): every write goes through the 003
//! actions and names the phone it came from.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{Sale, SaleLine, Shift, StockEntry, VoidRequest};
use app::services::AuditGate;
use common::{Kit, api_get, api_post, kit, sign_in};
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const KEY: &str = "draft-0001-0001-0001";

async fn open(app: &Application, token: &str) -> Value {
    let response = api_post(app, "/shifts", token, json!({ "float_minor": 50_000 })).await;
    response.assert_status(201);
    response.json()
}

fn every_kind(kit: &Kit, key: &str) -> Value {
    let p = &kit.pos;
    json!({
        "submit_key": key,
        "payment": "cash",
        "lines": [
            { "item_id": p.wash.id, "quantity": 1, "machine_id": p.washer.id, "shown_minor": 6_000 },
            { "item_id": p.dry.id, "quantity": 1, "machine_id": p.dryer.id, "shown_minor": 5_000 },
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
    let refused = api_post(&app, "/shifts", &ben, json!({ "float_minor": 0 })).await;
    refused.assert_status(409);
    refused.assert_json_path("code", json!("shift_open"));
    assert!(refused.json()["message"].as_str().unwrap().contains("ana"));
}

#[laravel::test]
async fn f010_as1_2_a_sale_of_every_kind_is_a_003_sale_naming_the_phone(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;

    let response = api_post(&app, "/sales", &token, every_kind(&kit, KEY)).await;
    response.assert_status(201);
    response.assert_json_path("total_minor", json!(39_000));
    response.assert_json_path("state", json!("recorded"));
    response.assert_json_path("lines.0.machine.name", json!(kit.pos.washer.name));
    let sale = Sale::find_or_fail(
        response.json()["id"]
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
async fn f010_as1_3_a_machine_is_required_for_washer_and_dryer_only(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    let line = |item: &app::models::CatalogueItem, price: i64| {
        json!({ "submit_key": format!("draft-{}-0000-0000", item.id), "payment": "cash",
                "lines": [{ "item_id": item.id, "quantity": 1, "shown_minor": price }] })
    };

    for (item, price) in [(&kit.pos.wash, 6_000), (&kit.pos.dry, 5_000)] {
        let response = api_post(&app, "/sales", &token, line(item, price)).await;
        response.assert_status(422);
        assert!(response.json()["errors"]["lines.0.machine_id"].is_array());
    }
    for (item, price) in [(&kit.product, 1_500), (&kit.service, 25_000)] {
        api_post(&app, "/sales", &token, line(item, price))
            .await
            .assert_status(201);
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
    let wash = item(kit.pos.wash.id);
    assert_eq!(wash["price_minor"], 6_000);
    assert!(wash.get("on_hand").is_none());
    let machines = body["machines"].as_array().unwrap();
    assert_eq!(machines.len(), 2);
}

#[laravel::test]
async fn f010_as1_5_the_same_submit_key_stores_one_sale(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;

    let first = api_post(&app, "/sales", &token, every_kind(&kit, KEY)).await;
    first.assert_status(201);
    let again = api_post(&app, "/sales", &token, every_kind(&kit, KEY)).await;
    again.assert_status(200);
    assert_eq!(first.json()["id"], again.json()["id"]);
    assert_eq!(Sale::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f010_a_stale_price_is_refused_price_changed(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    let mut body = every_kind(&kit, KEY);
    body["lines"][2]["shown_minor"] = json!(1_000);

    let response = api_post(&app, "/sales", &token, body).await;
    response.assert_status(409);
    response.assert_json_path("code", json!("price_changed"));
    assert!(response.json()["errors"].get("_code").is_none());
}

#[laravel::test]
async fn f010_selling_without_an_own_open_shift_is_refused(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let response = api_post(&app, "/sales", &token, every_kind(&kit, KEY)).await;
    response.assert_status(409);
    response.assert_json_path("code", json!("no_open_shift"));
    api_get(&app, "/shifts/current", &token)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn f010_as1_7_closing_from_the_app_ends_the_session(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    open(&app, &token).await;
    api_post(&app, "/sales", &token, every_kind(&kit, KEY))
        .await
        .assert_status(201);

    let closing = api_post(
        &app,
        "/shifts/current/closing",
        &token,
        json!({ "counted_minor": 89_000 }),
    )
    .await;
    closing.assert_status(200);
    closing.assert_json_path("summary.expected_minor", json!(89_000));
    closing.assert_json_path("summary.difference_minor", json!(0));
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
    let sale = api_post(&app, "/sales", &token, every_kind(&kit, KEY))
        .await
        .json();
    let path = format!("/sales/{}/void-requests", sale["id"].as_str().unwrap());

    let response = api_post(&app, &path, &token, json!({ "reason": "wrong machine" })).await;
    response.assert_status(201);
    let request = VoidRequest::query().first().await.unwrap().unwrap();
    assert_eq!(request.phone_id, Some(kit.phone.id));
    let again = api_post(&app, &path, &token, json!({ "reason": "again" })).await;
    again.assert_status(409);
    again.assert_json_path("code", json!("void_live"));

    let current = api_get(&app, "/shifts/current", &token).await;
    current.assert_json_path("sales.0.state", json!("void_pending"));
}

#[laravel::test]
async fn f010_sc006_another_attendants_sale_is_out_of_reach(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    open(&app, &ana).await;
    let sale = api_post(&app, "/sales", &ana, every_kind(&kit, KEY))
        .await
        .json();
    let path = format!("/sales/{}/void-requests", sale["id"].as_str().unwrap());

    let ben = sign_in(&app, "ben").await;
    api_post(&app, &path, &ben, json!({ "reason": "not mine" }))
        .await
        .assert_status(404);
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
    api_post(&app, "/sales", &token, every_kind(&kit, KEY))
        .await
        .assert_status(201);
    api_post(
        &app,
        "/shifts/current/closing",
        &token,
        json!({ "counted_minor": 89_000 }),
    )
    .await
    .assert_status(200);
    assert_eq!(SaleLine::query().count().await.unwrap(), 4);
    http.assert_sent_count(0);
}

#[laravel::test]
async fn f010_recording_stops_while_history_is_broken(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    app.swap(AuditGate::new(false));
    refused(&app, "/shifts", &token, json!({ "float_minor": 0 })).await;

    app.swap(AuditGate::new(true));
    open(&app, &token).await;
    let sale = api_post(&app, "/sales", &token, every_kind(&kit, KEY)).await;
    sale.assert_status(201);
    let voids = format!(
        "/sales/{}/void-requests",
        sale.json()["id"].as_str().unwrap()
    );
    let stock = StockEntry::query().count().await.unwrap();

    app.swap(AuditGate::new(false));
    let second = every_kind(&kit, "draft-0002-0002-0002");
    refused(&app, "/sales", &token, second).await;
    refused(&app, &voids, &token, json!({ "reason": "wrong item" })).await;
    let delivery = json!({
        "submit_key": "stock-0001-0001-0001",
        "type": "stock_in",
        "entries": [{ "item_id": kit.product.id, "quantity": 48 }],
    });
    refused(&app, "/stock-entries", &token, delivery).await;
    let closing = json!({ "counted_minor": 0 });
    refused(&app, "/shifts/current/closing", &token, closing).await;

    assert_eq!(Sale::query().count().await.unwrap(), 1);
    assert_eq!(VoidRequest::query().count().await.unwrap(), 0);
    assert_eq!(StockEntry::query().count().await.unwrap(), stock);
    let shift = Shift::open_in(kit.pos.shop.id).await.unwrap();
    assert!(shift.is_some(), "the shift stays open");
    api_get(&app, "/catalogue", &token).await.assert_status(200);
}

async fn refused(app: &Application, path: &str, token: &str, body: Value) {
    let response = api_post(app, path, token, body).await;
    response.assert_status(503);
    response.assert_json_path("code", json!("audit_broken"));
}
