//! f005 on every owner screen: the shared props and banners, the Error page, and the web rules
//! that the JSON API does not take.

use crate::common;

use app::actions::accounts::{self, NewAccount};
use app::actions::{setup, shops};
use app::models::{Account, AccountStatus, Meter, Shop, User};
use app::services::{AuditGate, Secret, SecretBox};
use common::{PASSWORD, USERNAME};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

const TAPO_PASSWORD: &str = "tapo-Secret-42";

async fn owner() -> User {
    setup::create_owner(USERNAME.into(), Secret::new(PASSWORD.into()), 0)
        .await
        .unwrap()
}

async fn shop(owner: &User, name: &str) -> Shop {
    let new = shops::NewShop {
        name: name.into(),
        time_zone: "Asia/Manila".into(),
    };
    shops::create(owner.id, new, now()).await.unwrap()
}

async fn account(owner: &User, shop: &Shop) -> Account {
    let new = NewAccount {
        vendor: "simulated".to_owned(),
        username: "tapo@example.test".into(),
        password: Secret::new(TAPO_PASSWORD.into()),
    };
    let secrets = SecretBox::from_bytes([7; 32]);
    app::support::transaction::write(async || {
        accounts::create(owner.id, shop.id, &new, &secrets, now()).await
    })
    .await
    .unwrap()
}

fn now() -> i64 {
    app::support::now_ms()
}

#[laravel::test]
async fn f005_every_page_gets_owner_shops_current_shop_banners_and_labels(app: Application) {
    let owner = owner().await;
    let main = shop(&owner, "Main").await;
    let second = shop(&owner, "Second").await;
    app.get("/system")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("owner.username", USERNAME)
        .equals(
            "shops",
            json!([
                { "id": main.id, "name": "Main", "time_zone": "Asia/Manila", "icon": null },
                { "id": second.id, "name": "Second", "time_zone": "Asia/Manila", "icon": null },
            ]),
        )
        .equals("currentShop.id", main.id)
        .equals("currentShop.gap_threshold_s", 10)
        .equals("banners", json!([]))
        .equals("labels.causes.auth_failed", "Meter refused the password")
        .equals("labels.statuses.no_reading", "No reading")
        .equals("labels.statuses.switched_off", "Switched off");
}

#[laravel::test]
async fn f005_banners_a_broken_history_and_a_refused_account_password(app: Application) {
    let owner = owner().await;
    let main = shop(&owner, "Main").await;
    let mut refused = account(&owner, &main).await;
    update!(refused {
        status: AccountStatus::NeedsPassword
    })
    .await
    .unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&main)
        .recycle(&refused)
        .create()
        .await
        .unwrap();
    app.swap(AuditGate::new(false));

    app.get("/system")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals(
            "banners",
            json!([
                {
                    "kind": "audit_broken",
                    "text": "The change history failed verification, so changes are refused.",
                    "href": "/system",
                },
                {
                    "kind": "needs_password",
                    "text": "The meters refused the password of account tapo@example.test, so its meters are not recording.",
                    "href": format!("/shops/{}/meters#password-{}", main.id, meter.id),
                },
            ]),
        );
}

#[laravel::test]
async fn f005_a_shop_that_does_not_exist_is_404(app: Application) {
    let owner = owner().await;
    app.get("/shops/999999/status")
        .acting_as(&owner)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn f005_an_unknown_address_is_the_404_error_page_signed_in_or_not(app: Application) {
    app.get("/no/such/page")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);

    let owner = owner().await;
    // An Inertia visit (with the current asset version) gets the same page.
    app.get("/no/such/page")
        .acting_as(&owner)
        .await
        .assert_not_found()
        .assert_inertia()
        .reload()
        .await
        .component("Error")
        .equals("error.status", 404);
}

#[laravel::test]
async fn f005_a_wrong_method_is_refused(app: Application) {
    let owner = owner().await;
    app.delete("/system")
        .acting_as(&owner)
        .await
        .assert_status(405);
}

#[laravel::test]
async fn f005_the_json_api_does_not_take_the_web_rules(app: Application) {
    let owner = owner().await;
    app.post("/api/shops")
        .acting_as(&owner)
        .header("sec-fetch-site", "cross-site")
        .json(json!({ "name": "Main", "time_zone": "UTC" }))
        .await
        .assert_status(201);
    let r = app.get("/api/no-such").acting_as(&owner).await;
    r.assert_not_found();
    assert_eq!(
        r.json(),
        json!({ "error": "not_found", "message": "not found" })
    );
}
