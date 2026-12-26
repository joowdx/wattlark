//! 015 `GET /payment-methods`: what the tablet can offer besides cash.

#[path = "f010_common/mod.rs"]
mod common;

use app::actions::payment_methods;
use app::models::{PaymentCode, PaymentMethod, PaymentMethodVersion, PhoneSession, Shop};
use app::support::now_ms;
use common::f003::*;
use common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn methods(app: &Application, token: &str) -> Value {
    let response = api_get(app, "/payment-methods", token).await;
    response.assert_ok();
    response.json()
}

#[laravel::test]
async fn f015_the_app_gets_the_methods_that_are_on_by_name(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    let token = kit.session(&p.ana).await;
    let bpi = p.method("bpi").await;
    method_of(&p.shop, &p.owner, "Old bank", |v| v.off()).await;
    let elsewhere = Shop::factory().create().await.unwrap();
    method_of(&elsewhere, &p.owner, "Another shop's", |v| v).await;

    assert_eq!(
        methods(&app, &token).await,
        json!({ "revision": 3, "methods": [
            { "id": bpi.method_id, "version_id": bpi.id, "name": "bpi", "asks_reference": true,
              "number": "0917 555 0123", "account": "0917 555 0123" },
            { "id": p.gcash.method_id, "version_id": p.gcash.id, "name": "GCash",
              "asks_reference": true, "number": "0917 555 0123", "account": "0917 555 0123" },
        ] })
    );
}

#[laravel::test]
async fn f015_the_app_gets_a_methods_code_and_the_names_on_it(app: Application) {
    let kit = kit().await;
    let (shop, owner) = (&kit.pos.shop, &kit.pos.owner);
    let token = kit.session(&kit.pos.ana).await;
    let method = PaymentMethod::factory()
        .recycle(shop)
        .create()
        .await
        .unwrap();
    let code = PaymentCode::factory()
        .recycle(shop)
        .recycle(&method)
        .recycle(owner)
        .create()
        .await
        .unwrap();
    PaymentMethodVersion::factory()
        .recycle(shop)
        .recycle(&method)
        .recycle(owner)
        .named("BPI")
        .code(&code)
        .state(|v, _| v.full_name(Some("Maria Santos")))
        .create()
        .await
        .unwrap();

    let body = methods(&app, &token).await;
    assert_eq!(
        body["methods"][0]["code"],
        json!({ "content": code.content, "kind": code.kind, "account_name": "MA*** S.",
                "full_name": "Maria Santos", "takes_amount": false })
    );
    assert_eq!(body["methods"][0].get("number"), None);
    assert_eq!(body["methods"][0]["account"], "09170004321");
}

/// Every change raises it, also one that turns a method off or deletes it (research R7).
#[laravel::test]
async fn f015_the_revision_rises_with_every_change(app: Application) {
    let kit = kit().await;
    let token = kit.session(&kit.pos.ana).await;
    let first = methods(&app, &token).await["revision"].as_i64().unwrap();
    kit.pos.changed(&kit.pos.gcash, "GCash", false).await;
    let body = methods(&app, &token).await;
    let second = body["revision"].as_i64().unwrap();
    assert!(second > first);
    assert_eq!(body["methods"], json!([]));

    let method = PaymentMethod::find_or_fail(kit.pos.gcash.method_id);
    let method = method.await.unwrap();
    payment_methods::delete(kit.pos.owner.id, &method, now_ms())
        .await
        .unwrap();
    let body = methods(&app, &token).await;
    assert!(body["revision"].as_i64().unwrap() > second);
}

/// The app asks by itself, so asking must not keep an unused session alive.
#[laravel::test]
async fn f015_asking_for_the_methods_needs_a_session_and_is_no_use_of_it(app: Application) {
    let kit = kit().await;
    let response = api_get(&app, "/payment-methods", "nobody").await;
    response.assert_status(401);

    let token = kit.session(&kit.pos.ana).await;
    let before = PhoneSession::by_token(&token).await.unwrap().unwrap();
    methods(&app, &token).await;
    let after = PhoneSession::by_token(&token).await.unwrap().unwrap();
    assert_eq!(after.last_active_ms, before.last_active_ms);
}

/// A tablet hears of a change with its next contact, also with nobody signed in (AS7-3).
#[laravel::test]
async fn f015_as7_3_a_contact_tells_the_shops_revision(app: Application) {
    async fn told(app: &Application) -> i64 {
        let response = app
            .post("/api/attendant/v1/contact")
            .header("x-wattlark-app", APP)
            .header("x-wattlark-phone", PHONE_TOKEN)
            .json(json!({ "waiting": 0, "on_screen": true }))
            .await;
        response.assert_ok();
        response.json()["methods_revision"]
            .as_i64()
            .expect("the revision")
    }
    let kit = kit().await;
    let token = kit.session(&kit.pos.ana).await;
    let first = told(&app).await;
    assert_eq!(methods(&app, &token).await["revision"], first);

    let off = kit.pos.changed(&kit.pos.gcash, "GCash", false).await;
    let changed = told(&app).await;
    assert!(changed > first);
    kit.pos.changed(&off, "GCash", true).await;
    kit.pos.method("BPI").await;
    let added = told(&app).await;
    assert!(added > changed);

    method_of(&kit.pos.other_shop, &kit.pos.owner, "Elsewhere", |v| v).await;
    assert_eq!(told(&app).await, added);
}
