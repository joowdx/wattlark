//! The change history that starts after a rebuild (017 FR-019): its entries stand for the rows that
//! were carried over, like the entries that first recorded them, and the owner can read them.

use crate::f003_common;

use app::models::{
    AuditAction, AuditEntity, CatalogueItem, ChainStatus, PaymentCode, PaymentMethod,
    PaymentMethodVersion, StockEntry, User,
};
use app::services::{AuditGate, sales_ledger, stock_ledger};
use f003_common::ledger::{record, run};
use f003_common::{Pos, last_entry, pos};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn carried(p: &Pos, entity: AuditEntity, id: Uuid, data: Value) {
    record(&p.owner, &p.shop, entity, id, AuditAction::CarryOver, data).await;
}

struct Rebuilt {
    p: Pos,
    bpi: PaymentMethodVersion,
    code: PaymentCode,
    stock: StockEntry,
}

/// The shop as a rebuild leaves it: its prices, GCash, BPI with a code, and 24 of the detergent.
async fn rebuilt() -> Rebuilt {
    let p = pos().await;
    for item in [&p.wash, &p.dry, &p.detergent] {
        let price = item.current_price().await.unwrap().unwrap();
        let data = sales_ledger::price_data(&price);
        carried(&p, AuditEntity::Item, item.id, data).await;
    }
    let method = PaymentMethod::factory()
        .recycle(&p.shop)
        .create()
        .await
        .unwrap();
    let code = PaymentCode::factory()
        .recycle(&p.shop)
        .recycle(&method)
        .recycle(&p.owner)
        .create()
        .await
        .unwrap();
    let bpi = PaymentMethodVersion::factory()
        .recycle(&p.shop)
        .recycle(&method)
        .recycle(&p.owner)
        .named("BPI")
        .code(&code)
        .create()
        .await
        .unwrap();
    for (version, code) in [(&p.gcash, None), (&bpi, Some(&code))] {
        let data = sales_ledger::method_data(version, code);
        carried(&p, AuditEntity::PaymentMethod, version.method_id, data).await;
    }
    let product = CatalogueItem::factory()
        .recycle(&p.shop)
        .product("sachet")
        .create()
        .await
        .unwrap();
    let stock = StockEntry::factory()
        .recycle(&p.shop)
        .recycle(&product)
        .recycle(&p.owner)
        .opening(24)
        .create()
        .await
        .unwrap();
    let data = stock_ledger::stock_data(&stock);
    carried(&p, AuditEntity::Stock, stock.id, data).await;
    Rebuilt {
        p,
        bpi,
        code,
        stock,
    }
}

async fn verdict() -> ChainStatus {
    AuditGate::new(true).verify().await.unwrap()
}

/// `change` is made past the app; the entry that `row` was carried over with no longer agrees.
async fn assert_found(trigger: &str, change: &str, row: Uuid) {
    run(&format!("DROP TRIGGER {trigger}")).await.unwrap();
    assert!(run(change).await.unwrap() > 0, "{change}");
    let first_bad_id = last_entry(row).await.id;
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}

#[laravel::test]
async fn f017_as3_2_what_was_carried_over_agrees_with_the_history(_app: Application) {
    rebuilt().await;
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
}

#[laravel::test]
async fn f017_as3_2_a_carried_price_changed_past_the_app_is_found(_app: Application) {
    let wash = rebuilt().await.p.wash.id;
    let change = format!("UPDATE item_prices SET price_minor = 1 WHERE item_id = '{wash}'");
    assert_found("item_prices_no_update", &change, wash).await;
}

#[laravel::test]
async fn f017_as3_2_a_carried_method_changed_past_the_app_is_found(_app: Application) {
    let bpi = rebuilt().await.bpi;
    let change = format!(
        "UPDATE payment_method_versions SET name = 'Mine' WHERE id = '{}'",
        bpi.id
    );
    assert_found("payment_method_versions_end_only", &change, bpi.method_id).await;
}

#[laravel::test]
async fn f017_as3_2_a_carried_code_changed_past_the_app_is_found(_app: Application) {
    let rebuilt = rebuilt().await;
    let change = format!(
        "UPDATE payment_codes SET account_name = 'Me' WHERE id = '{}'",
        rebuilt.code.id
    );
    assert_found("payment_codes_no_update", &change, rebuilt.bpi.method_id).await;
}

#[laravel::test]
async fn f017_as3_2_a_carried_stock_changed_past_the_app_is_found(_app: Application) {
    let stock = rebuilt().await.stock.id;
    let change = format!("UPDATE stock_entries SET delta = 25 WHERE id = '{stock}'");
    assert_found("stock_entries_no_update", &change, stock).await;
}

/// Who and what of each entry, oldest first.
async fn history(app: &Application, owner: &User) -> Vec<(String, String)> {
    let page = app.get("/system").acting_as(owner).await.assert_inertia();
    let rows = page.prop("history").and_then(|h| h.as_array()).unwrap();
    let text = |v: &Value| v.as_str().unwrap().to_owned();
    rows.iter()
        .rev()
        .map(|r| (text(&r["who"]), text(&r["what"])))
        .collect()
}

#[laravel::test]
async fn f017_as3_2_the_owner_reads_what_was_carried_over(app: Application) {
    let p = rebuilt().await.p;
    let shop = json!({
        "copy": "before-rebuild-20261225-141500",
        "kept": { "users": 3 },
        "left_out": { "sales": 214 },
        "old_history": { "entries": 1_204, "last_hash": "c0ffee" },
    });
    let user =
        json!({ "username": "ana", "role": "attendant", "shop_id": p.shop.id, "enabled": true });
    let account = json!({ "vendor": "tapo", "username": "meters", "status": "ok" });
    let meter = json!({ "model": "P110", "enabled": true });
    let machine = json!({
        "name": "Washer 1", "kind": "washer", "profile_id": p.washer.profile_id, "active": true,
    });
    let fitted = json!({ "machine_id": p.washer.id, "channel_id": uuid7() });
    let phone = json!({ "name": "Counter tablet", "revoked": false });
    let things = [
        (AuditEntity::Shop, shop),
        (AuditEntity::User, user),
        (AuditEntity::Account, account),
        (AuditEntity::Meter, meter),
        (AuditEntity::Machine, machine),
        (AuditEntity::Assignment, fitted),
        (AuditEntity::Phone, phone),
    ];
    for (entity, data) in things {
        carried(&p, entity, uuid7(), data).await;
    }
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));

    let rows = history(&app, &p.owner).await;

    let says = [
        (
            "Set-up carried over",
            " from the data before — copy: before-rebuild-20261225-141500",
        ),
        (
            "User #",
            " carried over — enabled: yes; role: attendant; username: ana",
        ),
        (
            "Account #",
            " carried over — status: ok; username: meters; vendor: tapo",
        ),
        ("Meter #", " carried over — enabled: yes; model: P110"),
        (
            "Machine #",
            " carried over — active: yes; kind: washer; name: Washer 1",
        ),
        ("Meter on machine #", " carried over"),
        (
            "Device #",
            " carried over — name: Counter tablet; revoked: no",
        ),
    ];
    let rows = &rows[rows.len() - says.len()..];
    for ((who, what), (starts, ends)) in rows.iter().zip(says) {
        assert_eq!(who, "owner");
        assert!(what.starts_with(starts) && what.ends_with(ends), "{what}");
    }
}
