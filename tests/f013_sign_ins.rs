//! 013 research R5: a password sign-in leaves a sign-in the tablet's records can name, and every
//! way it ends.

#[path = "f013_common/mod.rs"]
mod common;

use app::models::{EndReason, PhoneSession, Shift, SignInEnd, token_hash};
use app::support::now_ms;
use common::f010::{api_get, kit, stored};
use common::{Signed, sign_in, stored_sign_in};
use laravel::testing::prelude::*;
use serde_json::json;

async fn session(signed: &Signed) -> PhoneSession {
    PhoneSession::by_token(&signed.token)
        .await
        .unwrap()
        .unwrap()
}

async fn ended(signed: &Signed, reason: SignInEnd, since: i64) {
    let row = stored_sign_in(signed.sign_in).await;
    assert_eq!(row.end_reason, Some(reason));
    let at = row.ended_ms.expect("its end has a time");
    assert!((since..=now_ms()).contains(&at));
}

#[laravel::test]
async fn f013_as3_6_a_password_sign_in_leaves_a_sign_in_for_the_records(app: Application) {
    let kit = kit().await;
    let before = now_ms();
    let ana = sign_in(&app, "ana").await;

    let row = stored_sign_in(ana.sign_in).await;
    assert_eq!(
        (row.shop_id, row.phone_id, row.user_id),
        (kit.pos.shop.id, kit.phone.id, kit.pos.ana.id)
    );
    assert!((before..=now_ms()).contains(&row.from_ms));
    assert_eq!(row.key_hash, token_hash(&ana.key), "only its hash is kept");
    assert_eq!((row.ended_ms, row.end_reason), (None, None));
    assert_eq!(session(&ana).await.sign_in_id, Some(row.id));
}

#[laravel::test]
async fn f013_as4_1_a_new_password_sign_in_renews_the_earlier_one(app: Application) {
    kit().await;
    let first = sign_in(&app, "ana").await;
    let since = now_ms();
    let second = sign_in(&app, "ana").await;

    ended(&first, SignInEnd::Renewed, since).await;
    assert_ne!(first.key, second.key);
    assert!(stored_sign_in(second.sign_in).await.ended_ms.is_none());
    assert_eq!(
        session(&first).await.end_reason,
        Some(EndReason::Replaced),
        "a tablet has one session"
    );
}

#[laravel::test]
async fn f013_as7_6_another_attendant_replaces_the_session_and_the_shift_stays_open(
    app: Application,
) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    stored(
        &app,
        &ana.token,
        "shift_open",
        json!({ "opening_float_minor": 0 }),
    )
    .await;

    let ben = sign_in(&app, "ben").await;

    let me = api_get(&app, "/me", &ana.token).await;
    me.assert_status(401);
    me.assert_json_path("code", json!("replaced"));
    api_get(&app, "/me", &ben.token).await.assert_status(200);
    let open = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    assert_eq!(open.opened_by, kit.pos.ana.id);
    let row = stored_sign_in(ana.sign_in).await;
    assert!(row.ended_ms.is_none(), "her sign-in still names records");
}

#[laravel::test]
async fn f013_as3_6_signing_out_keeps_the_sign_in(app: Application) {
    kit().await;
    let ana = sign_in(&app, "ana").await;
    app.delete("/api/attendant/v1/sessions/current")
        .header("x-wattlark-app", common::f010::APP)
        .token(&ana.token)
        .await
        .assert_status(204);
    assert!(stored_sign_in(ana.sign_in).await.ended_ms.is_none());
}

#[laravel::test]
async fn f013_as7_8_a_password_reset_ends_the_sign_in(app: Application) {
    let kit = kit().await;
    let (ana, ben) = (sign_in(&app, "ana").await, sign_in(&app, "ben").await);
    let since = now_ms();
    app.put(format!("/users/{}/password", kit.pos.ana.id))
        .acting_as(&kit.pos.owner)
        .form([
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect();
    ended(&ana, SignInEnd::PasswordReset, since).await;
    assert!(stored_sign_in(ben.sign_in).await.ended_ms.is_none());
}

#[laravel::test]
async fn f013_as6_4_a_disable_ends_the_sign_in(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let since = now_ms();
    app.patch(format!("/users/{}", kit.pos.ana.id))
        .acting_as(&kit.pos.owner)
        .form([("enabled", "0")])
        .await
        .assert_redirect();
    ended(&ana, SignInEnd::Disabled, since).await;
}

#[laravel::test]
async fn f013_as6_4_a_revoke_ends_every_sign_in_on_the_tablet(app: Application) {
    let kit = kit().await;
    let (ana, ben) = (sign_in(&app, "ana").await, sign_in(&app, "ben").await);
    let since = now_ms();
    app.delete(format!("/devices/{}", kit.phone.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_redirect();
    ended(&ana, SignInEnd::Revoked, since).await;
    ended(&ben, SignInEnd::Revoked, since).await;
}
