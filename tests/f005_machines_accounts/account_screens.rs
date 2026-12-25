//! Vendor accounts: add one, never show its password, enter it again (005 AS1-5, AS3-5).

use super::*;

#[laravel::test]
async fn f005_as1_5_accounts_add_one_and_never_show_its_password(app: Application) {
    let s = scene(&app).await;
    let (list, add) = (s.meters(), s.accounts());
    app.get(&list)
        .acting_as(&s.user)
        .await
        .assert_inertia()
        .component("Meters")
        .equals("vendors", ["simulated"])
        .equals("accounts", json!([]));

    let form = [
        ("vendor", "simulated"),
        ("username", USERNAME),
        ("password", PASSWORD),
    ];
    let r = app
        .post(&add)
        .acting_as(&s.user)
        .from(&list)
        .form(form)
        .follow_redirects()
        .await;
    assert!(!r.text().contains(PASSWORD));
    r.assert_inertia()
        .flash("success", format!("Account {USERNAME} added."))
        .first("accounts", |a| {
            a.equals("username", USERNAME).equals("status", "ok").etc()
        });

    app.post(&add)
        .acting_as(&s.user)
        .from(&list)
        .form(form)
        .await
        .assert_redirect_back_with_errors(&["username"])
        .assert_session_has_input("username", USERNAME)
        .assert_session_missing_input("password");
    let r = app
        .post(&add)
        .acting_as(&s.user)
        .from(&list)
        .form(form)
        .follow_redirects()
        .await;
    assert!(!r.text().contains(PASSWORD));
    r.assert_inertia()
        .equals("errors._code", "username_taken")
        .has("errors.username");
}

#[laravel::test]
async fn f005_as3_5_reenter_password_sets_its_time(app: Application) {
    let s = scene(&app).await;
    let account = s.k.account(s.k.shop.id, USERNAME).await;
    accounts::change_status(account.id, AccountStatus::NeedsPassword, "auth_failed")
        .await
        .unwrap();
    let list = s.meters();
    let page = app.get(&list).acting_as(&s.user).await.assert_inertia();
    page.component("Meters").equals(
        "labels.account_status.needs_password",
        "Password needs re-entry",
    );
    assert_eq!(
        row(&page, "accounts", account.id)["status"],
        "needs_password"
    );

    s.k.clock.advance(60_000);
    let fresh = "changed-in-the-app-9";
    let path = format!("/accounts/{}/password", account.id);
    app.put(&path)
        .acting_as(&s.user)
        .from(&list)
        .form([("password", fresh)])
        .await
        .assert_redirect_to(&list);
    let r = app
        .put(&path)
        .acting_as(&s.user)
        .from(&list)
        .form([("password", fresh)])
        .follow_redirects()
        .await;
    assert!(!r.text().contains(fresh));
    let page = r.assert_inertia();
    page.flash("success", "Password saved.");
    assert_eq!(
        row(&page, "accounts", account.id)["password_set_ms"],
        s.k.now()
    );
    let stored = Account::find(account.id).await.unwrap().unwrap();
    assert_eq!(stored.password_set_ms, s.k.now());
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
