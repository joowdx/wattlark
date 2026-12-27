//! What a meter asks for: an account, a password of its own, or nothing.

use app::models::{Account, AccountStatus, PasswordStatus};
use app::support::fake::{FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_VENDOR, MeterState};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::f022_adding::adding::{Adding, history_of};
use crate::f022_adding::common::meter_shop::{IP, MAC, MAC2};
use crate::f022_adding::common::{PASSWORD, USERNAME};
use crate::f022_adding::{NEW_LOGIN, NEW_PASSWORD, OWN_PASSWORD, body};

const REFUSED: &str = "The saved password of owner@example.test was refused. \
                       Type the one you set in the Simulated app.";

async fn accounts() -> usize {
    Account::query().get().await.unwrap().len()
}

#[laravel::test]
async fn f022_as2_3_an_account_of_the_shop_opens_the_meter(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let added = t
        .added(body(MAC, json!({ "account_id": t.account.id })))
        .await;
    assert_eq!(added["mac"], MAC);

    let meter = t.meter(MAC).await;
    assert_eq!(meter.account_id, Some(t.account.id));
    assert_eq!((&meter.password_ct, meter.open), (&None, false));
    assert_eq!(accounts().await, 1);
    assert_eq!(history_of("account").await.len(), 1, "only its own making");
}

#[laravel::test]
async fn f022_as2_3_a_new_account_is_made_with_its_first_meter(app: Application) {
    let t = Adding::new(&app).await;
    t.k.lan
        .add(IP, MeterState::new(MAC, NEW_LOGIN, NEW_PASSWORD));
    let new = json!({ "username": NEW_LOGIN, "password": NEW_PASSWORD });
    let added = t.added(body(MAC, new)).await;
    assert!(!added.to_string().contains(NEW_PASSWORD));

    let account = t.account_of(NEW_LOGIN).await;
    assert_eq!(t.meter(MAC).await.account_id, Some(account.id));
    assert_eq!(account.shop_id, t.k.shop.id);
    assert_eq!(
        account.vendor, FAKE_VENDOR,
        "as the meter's driver names it"
    );
    assert_eq!(account.status, AccountStatus::Ok);
    assert_eq!(t.password_of(&account), NEW_PASSWORD);

    let made = &history_of("account").await[0];
    assert_eq!(
        (made.action.as_str(), made.entity_id),
        ("create", account.id)
    );
    assert_eq!(made.actor_user_id, Some(t.owner.id));
    assert!(!made.data.contains(NEW_PASSWORD), "{}", made.data);
}

#[laravel::test]
async fn f022_as2_3_an_account_that_no_meter_uses_is_offered_again(app: Application) {
    let t = Adding::new(&app).await;
    let page = t.meters_page(&app).await;
    page.assert_inertia()
        .has_count("meters", 0)
        .has_count("accounts", 1)
        .equals("accounts.0.id", t.account.id);
}

/// For an account that no meter uses, and for one that another meter uses.
#[laravel::test]
async fn f022_as2_3_a_refused_saved_password_is_typed_anew_and_saved_with_the_meter(
    app: Application,
) {
    let t = Adding::new(&app).await;
    let mut old = PASSWORD;
    for (mac, new) in [(MAC, "changed-once"), (MAC2, "changed-twice")] {
        t.k.lan.add(IP, MeterState::new(mac, USERNAME, new));
        let refused = t
            .refused(body(mac, json!({ "account_id": t.account.id })))
            .await;
        assert_eq!(refused.is(), (422, "password_refused"));
        assert_eq!(refused.on("password"), REFUSED);

        let with = |password: &str| {
            let more = json!({ "account_id": t.account.id, "password": password });
            body(mac, more)
        };
        let refused = t.refused(with("wrong-password")).await;
        assert_eq!(refused.is(), (422, "password_refused"));
        refused.on("password");
        assert_eq!(t.password_of(&t.account_of(USERNAME).await), old);

        t.k.clock.advance(1000);
        t.added(with(new)).await;
        let account = t.account_of(USERNAME).await;
        assert_eq!(t.password_of(&account), new);
        assert_eq!(account.password_set_ms, t.k.now());
        assert_eq!(account.status, AccountStatus::Ok);
        assert_eq!(t.meter(mac).await.account_id, Some(account.id));

        let entry = &history_of("account").await[0];
        assert_eq!(entry.action, "set_password");
        assert_eq!(entry.actor_user_id, Some(t.owner.id));
        assert!(!entry.data.contains(new), "{}", entry.data);
        old = new;
    }
    assert_eq!(accounts().await, 1);
}

#[laravel::test]
async fn f022_as2_4_a_password_of_its_own_is_kept_with_the_meter(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_OWN_PASSWORD, IP, MAC, OWN_PASSWORD);
    let added = t
        .added(body(MAC, json!({ "password": OWN_PASSWORD })))
        .await;
    assert!(!added.to_string().contains(OWN_PASSWORD));

    let meter = t.meter(MAC).await;
    assert_eq!(t.own_password_of(&meter), OWN_PASSWORD);
    assert_eq!(meter.password_set_ms, Some(t.k.now()));
    assert_eq!(meter.password_status, PasswordStatus::Ok);
    assert_eq!((meter.account_id, meter.open), (None, false));
    assert_eq!(accounts().await, 1, "no account is made for it");
    for entry in history_of("meter").await {
        assert!(!entry.data.contains(OWN_PASSWORD), "{}", entry.data);
    }
}

#[laravel::test]
async fn f022_as2_5_a_meter_that_needs_nothing_is_added_with_nothing(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_NO_SIGN_IN, IP, MAC, "");
    let added = t
        .added(body(MAC, json!({ "machine_id": t.machine.id })))
        .await;
    assert_eq!(added["channels"][0]["machine_id"], json!(t.machine.id));

    let meter = t.meter(MAC).await;
    assert_eq!((meter.account_id, &meter.password_ct), (None, &None));
    assert_eq!(meter.password_status, PasswordStatus::Ok);
    assert!(!meter.open, "it can have no password");
}

#[laravel::test]
async fn f022_as2_5_a_meter_without_the_password_it_could_have_is_open(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_OWN_PASSWORD, IP, MAC, "");
    t.added(body(MAC, json!({}))).await;
    let meter = t.meter(MAC).await;
    assert_eq!((meter.open, &meter.password_ct), (true, &None));
    assert_eq!(meter.password_status, PasswordStatus::Ok);

    let wired = t.put(FAKE_OWN_PASSWORD, IP, MAC2, OWN_PASSWORD);
    assert_eq!(t.found_at(IP).await["sign_in"], "password");
    wired.set(|m| m.password = String::new());
    t.added(body(MAC2, json!({ "password": OWN_PASSWORD })))
        .await;
    assert!(t.meter(MAC2).await.open, "taken off after it was found");
}

#[laravel::test]
async fn f022_as2_6_the_form_says_that_the_password_was_refused(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let id = t.account.id.to_string();
    t.k.lan
        .add(IP, MeterState::new(MAC, USERNAME, NEW_PASSWORD));
    let form = [("mac", MAC), ("ip", IP), ("move", "false")];

    let saved = [&form[..], &[("account_id", id.as_str())]].concat();
    let page = t.page_after(&t.sent("meters", &saved).await).await;
    page.assert_inertia()
        .component("Meters")
        .equals("errors._code", "password_refused")
        .equals("errors.password", REFUSED)
        .has_count("meters", 0);

    let typed = [
        &form[..],
        &[("username", NEW_LOGIN), ("password", "typed-wrong")],
    ]
    .concat();
    let page = t.page_after(&t.sent("meters", &typed).await).await;
    page.assert_inertia()
        .equals("errors._code", "password_refused")
        .has("errors.password")
        .has_count("accounts", 1);
    page.assert_dont_see("typed-wrong");
    assert_eq!(t.found_at(IP).await["registered"], Value::Null);
}
