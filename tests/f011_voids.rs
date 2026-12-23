//! 011 AS1-6 and AS1-7: an owner's sale is marked as the owner's wherever it is listed, and only
//! the owner voids it.

mod f011_common;

use app::models::{Sale, SaleState, Shift};
use f011_common::f010::f003::*;
use f011_common::f010::{Kit, api_get, api_post, kit, sign_in};
use f011_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn void_by_owner(app: &Application, p: &Pos, sale: &Sale) {
    app.post(format!("/sales/{}/void-requests", sale.id))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("reason", "wrong item")])
        .await
        .assert_redirect_to(p.counter());
}

async fn state(sale: &Sale) -> SaleState {
    app::models::VoidHistory::of(&[sale.id])
        .await
        .unwrap()
        .remove(&sale.id)
        .unwrap_or_default()
        .state()
}

/// Ana's open shift with an owner's sale of ₱95.00 in it, and Ana signed in on the phone.
async fn shared_drawer(app: &Application) -> (Kit, Shift, Sale, String) {
    let k = kit().await;
    let shift = open_shift(app, &k.pos.ana, &k.pos).await;
    let lines = ninety_five(&k.pos).await;
    let sale = owner_sells(app, &k.pos, Some(&shift), None, &lines).await;
    let ana = sign_in(app, "ana").await;
    (k, shift, sale, ana)
}

#[laravel::test]
async fn f011_as1_6_the_owners_sale_is_marked_where_it_is_listed(app: Application) {
    let (k, shift, sale, ana) = shared_drawer(&app).await;
    let p = &k.pos;
    app.travel(1.minutes());
    let recorded = api_post(
        &app,
        "/sales",
        &ana,
        json!({
            "submit_key": "draft-0001-0001-0001",
            "payment": "cash",
            "lines": [{ "item_id": k.service.id, "quantity": 1, "shown_minor": 25_000 }],
        }),
    )
    .await;
    recorded.assert_status(201);
    recorded.assert_json_path("recorded_by", json!("ana"));
    recorded.assert_json_path("by_owner", json!(false));

    let current = api_get(&app, "/shifts/current", &ana).await.json();
    let rows = current["sales"].as_array().unwrap();
    let row = |id: &str| rows.iter().find(|s| s["id"] == id).unwrap();
    let owners = row(&sale.id.to_string());
    assert_eq!(
        (&owners["recorded_by"], &owners["by_owner"]),
        (&json!("owner"), &json!(true))
    );
    let anas = row(recorded.json()["id"].as_str().unwrap());
    assert_eq!(anas["by_owner"], json!(false));

    let place = json!({ "shift_id": shift.id, "attendant": "ana" });
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .has_count("sales", 1)
        .equals("sales.0.by_owner", true)
        .equals("sales.0.place", place.clone());
    let page = app
        .get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    let sales = page.prop("sales").unwrap().as_array().unwrap();
    let marks: Vec<_> = sales
        .iter()
        .map(|s| (&s["by_owner"], &s["place"]))
        .collect();
    assert_eq!(marks.len(), 2);
    assert!(marks.contains(&(&json!(true), &place)), "{marks:?}");
    assert!(marks.contains(&(&json!(false), &place)), "{marks:?}");
}

#[laravel::test]
async fn f011_as1_7_an_attendant_cannot_void_the_owners_sale(app: Application) {
    let (_, _, sale, ana) = shared_drawer(&app).await;
    let path = format!("/sales/{}/void-requests", sale.id);
    let refused = api_post(&app, &path, &ana, json!({ "reason": "wrong item" })).await;
    refused.assert_status(403);
    refused.assert_json_path("code", json!("owner_sale"));
    refused.assert_json_path(
        "message",
        json!("The owner recorded this sale. Ask the owner to void it."),
    );
    assert_eq!(count("void_requests").await, 0);
    assert_eq!(state(&sale).await, SaleState::Recorded);
}

#[laravel::test]
async fn f011_as1_7_the_owner_voids_at_once_with_and_without_a_shift(app: Application) {
    let p = pos().await;
    let lines = ninety_five(&p).await;
    let alone = owner_sells(&app, &p, None, None, &lines).await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let shared = owner_sells(&app, &p, Some(&shift), None, &lines).await;
    for sale in [&alone, &shared] {
        void_by_owner(&app, &p, sale).await;
        assert_eq!(state(sale).await, SaleState::Voided);
    }
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("shift.expected.minor", 50_000)
        .equals("shift.owner_cash", json!(null))
        .equals("shift.voided.minor", 9_500);
}

#[laravel::test]
async fn f011_as1_7_a_void_after_the_close_is_an_adjustment(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = ninety_five(&p).await;
    let sale = owner_sells(&app, &p, Some(&shift), None, &lines).await;
    phone::close(&p.ana, &shift, 59_500).await.unwrap();
    app.travel(1.minutes());
    void_by_owner(&app, &p, &sale).await;
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("shift.expected.minor", 59_500)
        .equals("shift.difference.minor", 0)
        .equals("shift.adjustment.minor", 9_500)
        .equals("shift.owner_cash", json!(null));
}
