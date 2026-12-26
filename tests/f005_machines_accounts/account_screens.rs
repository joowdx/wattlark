//! Vendor accounts: one is made with its first meter and never shows its password; a new password
//! is tried first (005 AS1-5, AS3-5, as 022 FR-009 and FR-010 changed them).

use super::*;

const IP2: &str = "192.168.1.51";
const UNTRIED: &str = "Password saved. No meter answered, so it could not be tried.";

/// Add meter with a new login.
fn new_login<'a>(mac: &'a str, ip: &'a str) -> [(&'static str, &'a str); 4] {
    [
        ("mac", mac),
        ("ip", ip),
        ("username", USERNAME),
        ("password", PASSWORD),
    ]
}

#[laravel::test]
async fn f005_as1_5_accounts_add_one_and_never_show_its_password(app: Application) {
    let s = scene(&app).await;
    let list = s.meters();
    app.get(&list)
        .acting_as(&s.user)
        .await
        .assert_inertia()
        .component("Meters")
        .equals("accounts", json!([]));

    s.put_meter(IP, MAC, PASSWORD);
    let r = app
        .post(&list)
        .acting_as(&s.user)
        .from(&list)
        .form(new_login(MAC, IP))
        .follow_redirects()
        .await;
    s.k.recorder.stop_all().await;
    assert!(!r.text().contains(PASSWORD));
    let account = Account::query().first().await.unwrap().expect("made");
    assert_eq!(account.status, AccountStatus::Ok);
    r.assert_inertia()
        .flash("success", "Meter added.")
        .equals(
            "accounts",
            json!([{ "id": account.id, "maker": "Simulated", "username": USERNAME }]),
        )
        .equals("meters.0.account_id", account.id)
        .equals("meters.0.password_needed", false);

    s.put_meter(IP2, MAC2, PASSWORD);
    let again = || {
        app.post(&list)
            .acting_as(&s.user)
            .from(&list)
            .form(new_login(MAC2, IP2))
    };
    again()
        .await
        .assert_redirect_back_with_errors(&["username"])
        .assert_session_has_input("username", USERNAME)
        .assert_session_missing_input("password");
    let r = again().follow_redirects().await;
    assert!(!r.text().contains(PASSWORD));
    r.assert_inertia()
        .equals("errors._code", "username_taken")
        .has("errors.username")
        .has_count("accounts", 1)
        .has_count("meters", 1);
}

#[laravel::test]
async fn f005_as3_5_reenter_password_sets_its_time(app: Application) {
    let s = scene(&app).await;
    let account = s.k.account(s.k.shop.id, USERNAME).await;
    let p = Meter::factory()
        .with_channels(1)
        .recycle(&s.k.shop)
        .recycle(&account)
        .state(|m, _| m.mac(MAC).last_ip(Some(IP.to_owned())))
        .create()
        .await
        .unwrap();
    accounts::change_status(account.id, AccountStatus::NeedsPassword, "auth_failed")
        .await
        .unwrap();
    let list = s.meters();
    let page = app.get(&list).acting_as(&s.user).await.assert_inertia();
    page.component("Meters").equals(
        "labels.account_status.needs_password",
        "Password needs re-entry",
    );
    let before = row(&page, "meters", p.id);
    assert_eq!(before["password_needed"], true);

    s.k.clock.advance(60_000);
    let fresh = "changed-in-the-app-9";
    let path = format!("/accounts/{}/password", account.id);
    let send = async || {
        let form = [("password", fresh)];
        let request = app.put(&path).acting_as(&s.user).from(&list).form(form);
        let r = request.follow_redirects().await;
        s.k.recorder.stop_all().await;
        assert!(!r.text().contains(fresh));
        r.assert_inertia()
    };

    // The meter takes the old one still: nothing is saved.
    let meter = s.put_meter(IP, MAC, PASSWORD);
    let page = send().await;
    page.url(&list)
        .equals("errors._code", "password_refused")
        .has("errors.password");
    assert_eq!(row(&page, "meters", p.id), before);

    meter.set(|m| m.password = fresh.to_owned());
    let page = send().await;
    page.url(&list).flash("success", "Password saved.");
    let after = row(&page, "meters", p.id);
    assert_eq!(after["password_set_ms"], s.k.now());
    assert_eq!(after["password_needed"], false);
    let stored = Account::find(account.id).await.unwrap().unwrap();
    assert_eq!(stored.password_set_ms, s.k.now());
    assert_eq!(stored.status, AccountStatus::Ok);

    // No meter answers: it is saved, and says that it was not tried.
    s.k.lan.set_reachable(false);
    s.k.clock.advance(60_000);
    let page = send().await;
    page.flash("success", UNTRIED);
    assert_eq!(row(&page, "meters", p.id)["password_set_ms"], s.k.now());
}

#[laravel::test]
async fn f005_changes_refused_when_history_broken_shows_reason(app: Application) {
    let s = scene(&app).await;
    let (m, _) = s.metered().await;
    app.swap(AuditGate::new(false));
    let before = audit_count().await;
    let list = s.machines();
    let page = app
        .patch(format!("/machines/{}", m.id))
        .acting_as(&s.user)
        .from(&list)
        .form([("name", "Renamed"), ("active", "1")])
        .follow_redirects()
        .await
        .assert_inertia();
    page.equals("errors._code", "audit_broken")
        .satisfies("errors._form", |m: String| {
            m.contains("change history failed verification")
        });
    assert_eq!(audit_count().await, before);
}
