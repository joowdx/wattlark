//! 015 contracts, "Changed shapes": what the app and the web are told about a sale and a shift
//! paid by methods.

#[path = "f013_common/mod.rs"]
mod f013_common;

use app::models::{PaymentCode, PaymentMethod, PaymentMethodVersion};
use f013_common::f010::f003::*;
use f013_common::f010::{Kit, api_get, kit, sign_in, stored};
use f013_common::{MINUTE, by_method, hour, opening, outcomes, sachets};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn sale_of(kit: &Kit) -> Value {
    json!({ "payment": "cash", "lines": [{ "item_id": kit.product.id, "quantity": 2, "shown_minor": 1_500 }] })
}

#[laravel::test]
async fn f015_the_app_is_told_the_method_of_a_sale_and_totals_by_method(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    let bpi = kit.pos.method("BPI").await;
    let mut sale = sale_of(&kit);
    by_method(&mut sale, &bpi, "BPI0001");
    let sale = stored(&app, &token, "sale", sale).await;
    assert_eq!(
        sale["method"],
        json!({ "id": bpi.method_id, "name": "BPI" })
    );
    assert_eq!(sale["reference"], "BPI0001");
    assert_eq!(sale["ref_source"], "typed");
    assert!(sale.get("gcash_ref").is_none());
    let cash = stored(&app, &token, "sale", sale_of(&kit)).await;
    assert!(cash["method"].is_null() && cash["reference"].is_null());

    let body = stored(
        &app,
        &token,
        "shift_close",
        json!({ "counted_minor": 53_000 }),
    )
    .await;
    let took = json!([{ "id": bpi.method_id, "name": "BPI", "total_minor": 3_000 }]);
    assert_eq!(body["summary"]["methods"], took, "{body}");
    assert!(!body.to_string().contains("gcash"), "{body}");
}

#[laravel::test]
async fn f015_the_app_is_told_a_sales_method_under_the_name_it_had(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    let bpi = kit.pos.method("BPI").await;
    let mut sale = sale_of(&kit);
    by_method(&mut sale, &bpi, "BPI0001");
    stored(&app, &token, "sale", sale).await;
    kit.pos.changed(&bpi, "BPI Savings", true).await;

    let body = api_get(&app, "/shifts/current", &token).await.json();
    assert_eq!(body["sales"][0]["method"]["name"], "BPI", "{body}");
}

#[laravel::test]
async fn f015_the_web_is_told_methods_wherever_it_was_told_gcash(app: Application) {
    let kit = kit().await;
    let p = &kit.pos;
    let shift = open_shift(&app, &p.ana, p).await;
    let bpi = p.method("BPI").await;
    let one = [p.line(&p.detergent, 1).await];
    for (version, number) in [(&bpi, "BPI0001"), (&p.gcash, "GCASH1")] {
        let key = submit_key(&app, &p.owner, p).await;
        let form = paid_form(&key, Some(version.id), Some(number), &one);
        record(&app, &p.owner, p, &shift, form).await;
    }
    let both = |m: Value| {
        let names: Vec<_> = m.as_array().unwrap().iter().map(|m| &m["name"]).collect();
        names == ["BPI", "GCash"] && taken_by(&m, "BPI") == 1_500
    };
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .satisfies("shift.methods", both)
        .satisfies("sales", |sales: Value| {
            let named = |n: &str| {
                let mut paid = sales.as_array().unwrap().iter().map(|s| &s["payments"][0]);
                paid.find(|p| p["method"]["name"] == n).unwrap().clone()
            };
            named("BPI")["reference"] == "BPI0001" && named("GCash")["ref_source"] == "typed"
        });
    app.get(p.path("/shifts"))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .satisfies("shifts.0.methods", both)
        .satisfies("totals.methods", both);
}

/// The Counter offers cash and the shop's methods that are on, by name.
#[laravel::test]
async fn f015_the_counter_offers_the_methods_that_are_on(app: Application) {
    let p = pos().await;
    let bpi = p.method("BPI").await;
    method_of(&p.shop, &p.owner, "Old bank", |v| v.off()).await;
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals(
            "methods",
            json!([
                { "id": bpi.method_id, "version_id": bpi.id, "name": "BPI", "asks_reference": true,
                  "number": "0917 555 0123", "code": null },
                { "id": p.gcash.method_id, "version_id": p.gcash.id, "name": "GCash", "asks_reference": true,
                  "number": "0917 555 0123", "code": null },
            ]),
        );
}

#[laravel::test]
async fn f015_a_held_sale_names_its_method_and_number(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let bpi = kit.pos.method("BPI").await;
    let mut sale = sachets(&kit, 1);
    by_method(&mut sale, &bpi, "BPI0001");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale.clone()),
        ana.record(3, "sale", from + 2 * MINUTE, sale),
    ];
    assert_eq!(outcomes(&app, &sent).await[2], "reference_used");
    app.get(kit.pos.path("/held"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
        .equals("open.0.content.method.name", "BPI")
        .equals("open.0.content.reference", "BPI0001");
}

/// 026: the account a method is paid to, typed or of its code, to compare a receipt with.
#[laravel::test]
async fn f026_as6_3_the_app_is_told_the_account_of_each_method(app: Application) {
    let kit = kit().await;
    let (shop, owner) = (&kit.pos.shop, &kit.pos.owner);
    let token = sign_in(&app, "ana").await;
    for (name, account) in [
        ("Bank A", "217020000001234567/09170004321"),
        ("Bank B", "/001999008765"),
        ("Bank C", "217020000007654321/"),
    ] {
        let method = PaymentMethod::factory().recycle(shop).create();
        let method = method.await.unwrap();
        let code = PaymentCode::factory()
            .recycle(shop)
            .recycle(&method)
            .recycle(owner)
            .state(move |c, _| c.account(account));
        let code = code.create().await.unwrap();
        let version = PaymentMethodVersion::factory()
            .recycle(shop)
            .recycle(&method)
            .recycle(owner);
        version.named(name).code(&code).create().await.unwrap();
    }
    let body = api_get(&app, "/payment-methods", &token).await.json();
    let methods = body["methods"].as_array().unwrap().iter();
    let told: Vec<_> = methods.map(|m| (&m["name"], &m["account"])).collect();
    let want = json!([
        ["Bank A", "09170004321"],
        ["Bank B", "001999008765"],
        ["Bank C", "217020000007654321"],
        ["GCash", "0917 555 0123"],
    ]);
    assert_eq!(json!(told), want);
}
