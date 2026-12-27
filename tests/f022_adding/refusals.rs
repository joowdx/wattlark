//! Each row of data-model.md "Rules on save". `Adding::refused` checks that nothing is saved.

use app::models::{Account, Shop};
use app::services::DriverError;
use app::support::fake::{
    Behaviour, FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_TWO_CHANNELS, MeterState,
};
use laravel::testing::prelude::*;
use serde_json::json;

use crate::f022_adding::adding::{Adding, NOWHERE};
use crate::f022_adding::common::meter_shop::{IP, MAC, MAC2};
use crate::f022_adding::common::{PASSWORD, USERNAME};
use crate::f022_adding::{NEW_LOGIN, NEW_PASSWORD, OWN_PASSWORD, body};

#[laravel::test]
async fn f022_as2_6_nothing_is_saved_when_the_password_is_refused(app: Application) {
    let t = Adding::new(&app).await;
    let plug = t.put_plug(IP, MAC);
    let wrong = json!({ "username": NEW_LOGIN, "password": NEW_PASSWORD });
    let refused = t.refused(body(MAC, wrong)).await;
    assert_eq!(refused.is(), (422, "password_refused"));
    refused.on("password");
    assert_eq!(plug.calls(), 1, "a refused password is tried once");

    let wired = t.put(FAKE_OWN_PASSWORD, IP, MAC, OWN_PASSWORD);
    let refused = t.refused(body(MAC, json!({ "password": "wrong" }))).await;
    assert_eq!(refused.is(), (422, "password_refused"));
    refused.on("password");
    assert_eq!(wired.calls(), 1);

    let refused = t.refused(body(MAC, json!({}))).await;
    assert_eq!(refused.status, 422);
    refused.on("password");
}

#[laravel::test]
async fn f022_as2_6_a_locked_meter_says_how_long_to_wait(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_OWN_PASSWORD, IP, MAC, OWN_PASSWORD)
        .set(|m| m.behaviour = Behaviour::Fail(DriverError::Locked));
    let refused = t
        .refused(body(MAC, json!({ "password": OWN_PASSWORD })))
        .await;
    assert_eq!(refused.is(), (422, "locked"));
    assert_eq!(
        refused.on("password"),
        "Too many wrong passwords. The meter is locked for a while. Try again in 5 minutes."
    );
}

#[laravel::test]
async fn f022_as2_6_the_address_must_have_a_supported_meter(app: Application) {
    let t = Adding::new(&app).await;
    let account = json!({ "account_id": t.account.id });
    let nobody = json!({ "mac": MAC, "ip": NOWHERE, "account_id": t.account.id });
    let refused = t.refused(nobody).await;
    assert_eq!(refused.is(), (422, "nothing_there"));
    refused.on("ip");

    t.k.lan.something_else(IP);
    let refused = t.refused(body(MAC, account.clone())).await;
    assert_eq!(refused.is(), (422, "not_a_meter"));
    refused.on("ip");

    // The second one tells its model only after the sign-in.
    for hides_model in [false, true] {
        let mut unknown = MeterState::new(MAC, USERNAME, PASSWORD);
        unknown.model = "X1".into();
        unknown.hides_model = hides_model;
        t.k.lan.add(IP, unknown);
        let refused = t.refused(body(MAC, account.clone())).await;
        assert_eq!(refused.is(), (422, "unsupported_model"), "{hides_model}");
        refused.on("ip");
    }
}

#[laravel::test]
async fn f022_as2_6_only_a_private_address_is_asked(app: Application) {
    let t = Adding::new(&app).await;
    for ip in ["8.8.8.8", "127.0.0.1", "meter.local", "192.168.1.20:80"] {
        let plug = t.put_plug(ip, MAC);
        let public = json!({ "mac": MAC, "ip": ip, "account_id": t.account.id });
        let refused = t.refused(public).await;
        assert_eq!(refused.status, 422, "{ip}");
        refused.on("ip");
        assert_eq!(plug.calls(), 0, "{ip} was sent a password");
    }
}

#[laravel::test]
async fn f022_as2_6_a_meter_that_measures_nothing_is_not_added(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_TWO_CHANNELS, IP, MAC, OWN_PASSWORD)
        .set(|m| m.channels.clear());
    let refused = t
        .refused(body(MAC, json!({ "password": OWN_PASSWORD })))
        .await;
    assert_eq!(refused.is(), (422, "no_channels"));
    refused.on("ip");
}

#[laravel::test]
async fn f022_as2_6_another_meter_at_the_address_is_not_added(app: Application) {
    let t = Adding::new(&app).await;
    let plug = t.put_plug(IP, MAC2);
    let chosen = body(MAC, json!({ "account_id": t.account.id }));
    let refused = t.refused(chosen).await;
    assert_eq!(refused.is(), (409, "other_meter"));
    assert_eq!(
        refused.message,
        "Another meter answers there now. Look again."
    );
    assert_eq!(plug.calls(), 0, "it was sent no password");
}

#[laravel::test]
async fn f022_as2_6_a_meter_is_added_once_on_the_whole_server(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let chosen = body(MAC, json!({ "account_id": t.account.id }));
    t.added(chosen.clone()).await;
    assert_eq!(t.refused(chosen).await.is(), (409, "mac_taken"));

    let other = Shop::factory().create().await.unwrap();
    t.had(&other, MAC2, IP, &[]).await;
    t.put_plug(IP, MAC2);
    let theirs = body(MAC2, json!({ "account_id": t.account.id }));
    let refused = t.refused(theirs).await;
    assert_eq!(refused.is(), (409, "other_shop"));
    assert!(!refused.message.contains(&other.name), "{refused:?}");
}

#[laravel::test]
async fn f022_as2_3_only_an_account_of_the_shop_and_the_maker_is_taken(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let other = Shop::factory().create().await.unwrap();
    let of_another_shop = t.k.account(other.id, USERNAME).await;
    let of_another_maker = Account::factory()
        .recycle(&t.k.shop)
        .state(|a, _| a.vendor("elsewhere"))
        .create()
        .await
        .unwrap();
    for account in [of_another_shop, of_another_maker] {
        let refused = t
            .refused(body(MAC, json!({ "account_id": account.id })))
            .await;
        assert_eq!(refused.status, 422, "{refused:?}");
        refused.on("account_id");
    }

    t.k.lan.remove(IP);
    let theirs = t.other_maker();
    theirs.add(IP, MeterState::of(FAKE_NO_SIGN_IN, MAC, ""));
    let refused = t
        .refused(body(MAC, json!({ "account_id": t.account.id })))
        .await;
    assert_eq!(refused.status, 422, "a maker without accounts: {refused:?}");
    refused.on("account_id");
}

#[laravel::test]
async fn f022_as2_3_a_login_the_shop_has_is_not_added_again(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let again = json!({ "username": USERNAME, "password": PASSWORD });
    let refused = t.refused(body(MAC, again)).await;
    assert_eq!(refused.is(), (422, "username_taken"));
    refused.on("username");
}
