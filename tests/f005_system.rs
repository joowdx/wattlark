//! f005 AS5: the System page, its storage estimate, the change-history check and the history.

use crate::common;

use std::sync::Arc;

use app::actions::accounts::{self, NewAccount};
use app::actions::machines::{self, NewMachine};
use app::actions::{setup, shops};
use app::models::{Account, AuditEntry, MachineKind, Shop, User};
use app::services::storage::StorageMonitor;
use app::services::{Secret, SecretBox};
use app::support::fake::FakeFreeSpace;
use common::{PASSWORD, USERNAME};
use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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

async fn machine(owner: &User, shop: &Shop, name: &str) {
    let new = NewMachine {
        name: name.into(),
        kind: MachineKind::Washer,
        profile_id: None,
    };
    machines::create(owner.id, shop.id, new).await.unwrap();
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

fn banner(page: &AssertablePage, kind: &str) -> Option<Value> {
    page.prop("banners")?
        .as_array()?
        .iter()
        .find(|b| b["kind"] == kind)
        .cloned()
}

async fn tamper(sql: String) {
    let conn = db::default_connection().unwrap();
    for drop in [
        "DROP TRIGGER audit_log_no_update",
        "DROP TRIGGER audit_log_no_delete",
        "DROP TRIGGER audit_log_chain",
    ] {
        conn.query(drop).statement().await.unwrap();
    }
    conn.query(db::sqlx::AssertSqlSafe(sql))
        .statement()
        .await
        .unwrap();
}

/// The audit chain's ids, newest first.
async fn chain() -> Vec<Uuid> {
    AuditEntry::page(u64::MAX, None)
        .await
        .unwrap()
        .into_iter()
        .map(|e| e.id)
        .collect()
}

/// 120 readings over the last two minutes of one meter of `shop`.
async fn readings(shop: &Shop, account: &Account) {
    let conn = db::default_connection().unwrap();
    let (shop, account, now) = (shop.id, account.id, now());
    let meter = laravel::str::uuid7();
    let device = format!(
        "INSERT INTO meters (id, shop_id, mac, driver, model, account_id, created_ms) \
         VALUES ('{meter}', '{shop}', 'AA:BB:CC:DD:EE:FF', 'simulated', 'P110M', '{account}', {now}); \
         INSERT INTO meter_channels (id, shop_id, meter_id, number) \
         VALUES ('{meter}', '{shop}', '{meter}', 1)"
    );
    conn.query(db::sqlx::AssertSqlSafe(device))
        .statement()
        .await
        .unwrap();
    for i in 1..=120 {
        let ts = now - i * 1000;
        let sql = format!(
            "INSERT INTO readings (channel_id, ts_ms, shop_id, power_w, relay_on) \
             SELECT id, {ts}, '{shop}', 1.5, 1 FROM meter_channels WHERE shop_id = '{shop}'"
        );
        conn.query(db::sqlx::AssertSqlSafe(sql))
            .statement()
            .await
            .unwrap();
    }
}

#[laravel::test]
async fn f005_as5_1_low_storage_shows_on_the_system_page_and_as_a_banner(app: Application) {
    let owner = owner().await;
    let main = shop(&owner, "Main").await;
    readings(&main, &account(&owner, &main).await).await;
    let free = Arc::new(FakeFreeSpace::new(1_000_000_000_000));
    app.swap(StorageMonitor::new(free.clone()));

    let page = app.get("/system").acting_as(&owner).await;
    page.assert_inertia()
        .component("System")
        .equals("storage.low", false)
        .equals("storage.days_left", "More than 10 years");
    assert!(banner(&page.assert_inertia(), "storage_low").is_none());

    let per_day: u64 = 120 * 96 * 24;
    free.set(Some(per_day * 7 / 2));
    let page = app.get("/system").acting_as(&owner).await;
    page.assert_inertia()
        .equals("storage.low", true)
        .equals("storage.days_left", "About 3 days");
    let b = banner(&page.assert_inertia(), "storage_low").expect("a storage banner");
    assert!(b["text"].as_str().unwrap().contains("about 3 days"));
    assert_eq!(b["href"], "/system");
}

#[laravel::test]
async fn f005_as5_2_checking_the_history_intact_then_broken(app: Application) {
    let owner = owner().await;
    let main = shop(&owner, "Main St").await;
    machine(&owner, &main, "Washer 1").await;
    machine(&owner, &main, "Washer 2").await;

    app.get("/system")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("audit_ok", true)
        .missing_flash("verify");
    app.post("/system/verify")
        .acting_as(&owner)
        .await
        .assert_redirect_to("/system");
    app.post("/system/verify")
        .acting_as(&owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("System")
        .flash(
            "verify",
            json!({ "ok": true, "entries": 4, "first_bad_id": null, "unrecorded": null }),
        );

    let second = chain().await[2];
    tamper(format!(
        "UPDATE audit_log SET entity_id = '{}' WHERE id = '{second}'",
        Uuid::nil()
    ))
    .await;
    let page = app
        .post("/system/verify")
        .acting_as(&owner)
        .follow_redirects()
        .await;
    page.assert_inertia()
        .flash(
            "verify",
            json!({ "ok": false, "entries": null, "first_bad_id": second, "unrecorded": null }),
        )
        .equals("audit_ok", false);
    let b = banner(&page.assert_inertia(), "audit_broken").expect("a broken-history banner");
    assert!(b["text"].as_str().unwrap().contains("failed verification"));
}

#[laravel::test]
async fn f005_as5_3_history_newest_first_paged_and_without_secrets(app: Application) {
    let owner = owner().await;
    let main = shop(&owner, "Main St").await;
    account(&owner, &main).await;
    for i in 1..=60 {
        machine(&owner, &main, &format!("Washer {i}")).await;
    }

    let mut path = "/system".to_owned();
    let mut seen: Vec<String> = Vec::new();
    let mut pages = 0;
    loop {
        let r = app.get(&path).acting_as(&owner).await;
        r.assert_ok();
        assert!(!r.text().contains(TAPO_PASSWORD) && !r.text().contains(PASSWORD));
        let page = r.assert_inertia();
        let prop = |path: &str| page.prop(path).cloned().unwrap_or(Value::Null);
        pages += 1;
        let history = prop("history");
        let rows = history.as_array().unwrap();
        let ids: Vec<String> = rows
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_owned())
            .collect();
        for row in rows {
            let what = row["what"].as_str().unwrap();
            for hidden in ["password_hash", "ciphertext", "nonce"] {
                assert!(!what.contains(hidden), "{what}");
            }
        }
        if pages == 1 {
            assert_eq!(prop("newest"), false);
            assert_eq!(rows[0]["who"], USERNAME);
            let what = rows[0]["what"].as_str().unwrap();
            assert!(what.starts_with("Machine #") && what.contains("added"));
            assert!(what.contains("Washer 60"), "{what}");
            assert_eq!(rows[0]["time_zone"], "Asia/Manila");
        } else {
            assert_eq!(prop("newest"), true);
        }
        seen.extend(ids.iter().cloned());
        match prop("older_before").as_str() {
            Some(older) => {
                assert_eq!(ids.len(), 50);
                assert_eq!(Some(older), ids.last().map(String::as_str));
                path = format!("/system?before={older}");
            }
            None => break,
        }
    }
    assert_eq!(pages, 2);
    let want: Vec<String> = chain().await.iter().map(Uuid::to_string).collect();
    assert_eq!(
        seen, want,
        "the whole chain, newest first, no repeats or gaps"
    );
}

#[laravel::test]
async fn f005_as5_3_a_bad_before_is_the_newest_page(app: Application) {
    let owner = owner().await;
    shop(&owner, "Main St").await;
    for bad in ["abc", "0", "-3"] {
        app.get(format!("/system?before={bad}"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .component("System")
            .equals("newest", false)
            .has_count("history", 2);
    }
}
