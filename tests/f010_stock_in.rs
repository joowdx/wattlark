//! US4 recording stock that comes in (AS4-1 to AS4-3): from the app and the owner's browser, with
//! an owner-only reversal.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{StockEntry, StockType};
use common::{Kit, api_post, kit, sign_in};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn stock_in(kit: &Kit, key: &str, quantity: Value) -> Value {
    json!({
        "submit_key": key, "type": "stock_in",
        "entries": [{ "item_id": kit.product.id, "quantity": quantity, "note": "Supplier drop" }],
    })
}

#[laravel::test]
async fn f010_as4_1_an_attendant_records_a_delivery(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let response = api_post(
        &app,
        "/stock-entries",
        &token,
        stock_in(&kit, "stock-0001-0001-01", json!(48)),
    )
    .await;
    response.assert_status(201);
    let body = response.json();
    assert_eq!(body["on_hand"][kit.product.id.to_string()], 72);
    assert_eq!(body["entries"][0]["type"], "stock_in");
    assert_eq!(body["entries"][0]["delta"], 48);

    let entry = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::StockIn))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(entry.recorded_by, kit.pos.ana.id);
    assert_eq!(entry.phone_id, Some(kit.phone.id));
    assert_eq!(entry.note.as_deref(), Some("Supplier drop"));

    let list = common::api_get(&app, "/stock", &token).await;
    list.assert_ok();
    let items = list.json()["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 1, "only products are listed");
    assert_eq!(items[0]["on_hand"], 72);
}

#[laravel::test]
async fn f010_as4_2_zero_negative_and_fractional_units_are_refused(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    for quantity in [json!(0), json!(-3), json!(1.5)] {
        api_post(
            &app,
            "/stock-entries",
            &token,
            stock_in(&kit, "stock-0001-0001-01", quantity),
        )
        .await
        .assert_status(422);
    }
    let service = json!({
        "submit_key": "stock-0001-0001-02", "type": "stock_in",
        "entries": [{ "item_id": kit.service.id, "quantity": 2 }],
    });
    api_post(&app, "/stock-entries", &token, service)
        .await
        .assert_status(422);
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 24);
}

#[laravel::test]
async fn f010_as4_1_a_retried_submission_is_stored_once(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    for status in [201, 200] {
        api_post(
            &app,
            "/stock-entries",
            &token,
            stock_in(&kit, "stock-0001-0001-01", json!(6)),
        )
        .await
        .assert_status(status);
    }
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 30);
}

#[laravel::test]
async fn f010_as4_1_the_owner_records_a_delivery_in_the_browser(app: Application) {
    let kit = kit().await;
    app.post(format!("/shops/{}/stock-entries", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .form([
            ("submit_key", "stock-0001-0001-01"),
            ("type", "stock_in"),
            ("entries[0][item_id]", &kit.product.id.to_string()),
            ("entries[0][quantity]", "12"),
        ])
        .await
        .assert_redirect();
    let entry = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::StockIn))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (entry.recorded_by, entry.phone_id),
        (kit.pos.owner.id, None)
    );
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 36);
}

#[laravel::test]
async fn f010_as4_3_the_owner_reverses_a_mistake_and_the_original_stays(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let body = api_post(
        &app,
        "/stock-entries",
        &token,
        stock_in(&kit, "stock-0001-0001-01", json!(48)),
    )
    .await
    .json();
    let id = body["entries"][0]["id"].as_str().unwrap().to_owned();
    let path = format!("/stock-entries/{id}/reversal");

    app.post(&path)
        .acting_as(&kit.pos.owner)
        .form([("note", "")])
        .await
        .assert_redirect();
    assert_eq!(
        StockEntry::on_hand(kit.product.id).await.unwrap(),
        72,
        "a reversal needs a note"
    );

    app.post(&path)
        .acting_as(&kit.pos.owner)
        .form([("note", "Counted the box twice")])
        .await
        .assert_redirect();
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 24);
    let original = StockEntry::find(id.parse::<laravel::str::Uuid>().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(original.delta, 48);
    let reversal = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::Reversal))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (reversal.delta, reversal.reverses_id),
        (-48, Some(original.id))
    );

    app.post(&path)
        .acting_as(&kit.pos.owner)
        .form([("note", "Again")])
        .await
        .assert_redirect();
    assert_eq!(
        StockEntry::on_hand(kit.product.id).await.unwrap(),
        24,
        "reversed once"
    );
}

#[laravel::test]
async fn f010_as4_3_an_attendant_cannot_reverse(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    let body = api_post(
        &app,
        "/stock-entries",
        &token,
        stock_in(&kit, "stock-0001-0001-01", json!(48)),
    )
    .await
    .json();
    let path = format!(
        "/stock-entries/{}/reversal",
        body["entries"][0]["id"].as_str().unwrap()
    );
    let status = api_post(&app, &path, &token, json!({ "note": "mine" }))
        .await
        .status();
    assert!(matches!(status.as_u16(), 404 | 405), "got {status}");
    let web = app
        .post(&path)
        .acting_as(&kit.pos.ana)
        .form([("note", "mine")])
        .await
        .status();
    assert!(matches!(web.as_u16(), 403 | 404), "got {web}");
    assert_eq!(StockEntry::on_hand(kit.product.id).await.unwrap(), 72);
}
