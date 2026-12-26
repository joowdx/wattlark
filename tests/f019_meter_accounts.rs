//! 019 User Story 2 on the server: the accounts are sent to the Meters page, adding one comes back
//! there, both links about a refused password lead there, and the Accounts page is gone.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use app::actions::accounts;
use app::actions::machine_statuses::next_step;
use app::models::{AccountStatus, AuditEntry, GapCause, Meter, User};
use app::services::Clock;
use common::{Kit, PASSWORD, USERNAME, kit};
use laravel::testing::prelude::*;

/// An owner, a shop, and the app on the kit's fake LAN, key and clock.
async fn scene(app: &Application) -> (Kit, User, String) {
    let k = kit().await;
    let owner = User::find(k.owner).await.unwrap().unwrap();
    app.swap(k.recorder.clone());
    app.swap(k.secrets.clone());
    app.swap_as(k.clock.clone() as Arc<dyn Clock>);
    let meters = format!("/shops/{}/meters", k.shop.id);
    (k, owner, meters)
}

#[laravel::test]
async fn f019_as2_3_the_meters_page_is_sent_the_accounts(app: Application) {
    let (k, owner, meters) = scene(&app).await;
    let account = k.account(k.shop.id, USERNAME).await;

    app.get(&meters)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Meters")
        .equals("vendors", ["simulated"])
        .first("accounts", |a| {
            a.equals("id", account.id)
                .equals("username", USERNAME)
                .equals("status", "ok")
                .etc()
        });
}

#[laravel::test]
async fn f019_as2_4_adding_an_account_comes_back_to_meters(app: Application) {
    let (k, owner, meters) = scene(&app).await;
    let form = [
        ("vendor", "simulated"),
        ("username", USERNAME),
        ("password", PASSWORD),
    ];
    let add = format!("/shops/{}/accounts", k.shop.id);
    let added = app
        .post(&add)
        .acting_as(&owner)
        .from(&meters)
        .form(form)
        .await;
    added.assert_redirect_to(&meters);

    let page = app
        .get(&meters)
        .acting_as(&owner)
        .with_cookies_from(&added)
        .await;
    assert!(!page.text().contains(PASSWORD), "the password is shown");
    page.assert_inertia()
        .component("Meters")
        .flash("success", format!("Account {USERNAME} added."));
    let last = AuditEntry::page(1, None).await.unwrap().remove(0);
    assert_eq!(
        (last.entity.to_string(), last.action.to_string()),
        ("account".into(), "create".into())
    );
}

#[laravel::test]
async fn f019_as2_6_both_links_lead_to_the_field_for_a_new_password_on_meters(app: Application) {
    let (k, owner, meters) = scene(&app).await;
    let account = k.account(k.shop.id, USERNAME).await;
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&k.shop)
        .recycle(&account)
        .create()
        .await
        .unwrap();
    accounts::change_status(account.id, AccountStatus::NeedsPassword, "auth_failed")
        .await
        .unwrap();
    let field = format!("{meters}#password-{}", meter.id);

    app.get(format!("/shops/{}/machines", k.shop.id))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("banners.0.kind", "needs_password")
        .equals("banners.0.href", &field);
    let next = next_step(GapCause::AuthFailed, k.shop.id, meter.id);
    assert_eq!(next.map(|n| n.href), Some(field));
}

#[laravel::test]
async fn f019_sc005_the_accounts_page_is_gone_and_nothing_links_to_it(app: Application) {
    let (k, owner, _) = scene(&app).await;
    app.get(format!("/shops/{}/accounts", k.shop.id))
        .acting_as(&owner)
        .await
        .assert_status(404);

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    files_in(&root.join("src"), &mut files);
    files_in(&root.join("resources/js"), &mut files);
    for file in files {
        if file
            .components()
            .any(|part| part.as_os_str() == "__tests__")
        {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap_or_default();
        // The addresses of adding an account and saving its password are only where routes are.
        let routes = file.starts_with(root.join("src/routes"))
            || file.ends_with("resources/js/lib/routes.ts");
        let address = if routes { "/accounts#" } else { "/accounts" };
        for link in [address, "accounts.index", "pages/Accounts"] {
            assert!(!text.contains(link), "{} has {link}", file.display());
        }
    }
    assert!(!root.join("resources/js/pages/Accounts.tsx").exists());
}

fn files_in(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_in(&path, out);
        } else {
            out.push(path);
        }
    }
}
