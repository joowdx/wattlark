//! The 010 schema refuses bad writes past the app: phones, enrolment codes, phone sessions, the
//! stock ledger and the new item kinds (data-model.md).

use crate::f003_common;

use app::models::{CatalogueItem, Phone, Shop, User};
use f003_common::ledger::{refused, run};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

struct Fx {
    owner: User,
    shop: Shop,
    product: CatalogueItem,
    service: CatalogueItem,
    phone: Phone,
}

async fn fx() -> Fx {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let product = CatalogueItem::factory()
        .recycle(&shop)
        .product("sachet")
        .create()
        .await
        .unwrap();
    let service = CatalogueItem::factory()
        .recycle(&shop)
        .service()
        .create()
        .await
        .unwrap();
    let phone = Phone::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    Fx {
        owner,
        shop,
        product,
        service,
        phone,
    }
}

async fn accepted(sql: &str) {
    assert_eq!(run(sql).await.map(|_| ()), Ok(()), "{sql}");
}

/// An insert into stock_entries of `item` with the given extra columns and values.
fn entry(fx: &Fx, item: Uuid, columns: &str, values: &str) -> String {
    format!(
        "INSERT INTO stock_entries (id, shop_id, item_id, recorded_by, ts_ms, arrived_ms, {columns})
         VALUES ('{}', '{}', '{item}', '{}', 1, 1, {values})",
        uuid7(),
        fx.shop.id,
        fx.owner.id
    )
}

#[laravel::test]
async fn f010_as6_4_stock_entries_cannot_be_changed_or_deleted(_app: Application) {
    let fx = fx().await;
    accepted(&entry(&fx, fx.product.id, "type, delta", "'stock_in', 5")).await;
    refused("UPDATE stock_entries SET delta = 50").await;
    refused("UPDATE stock_entries SET note = 'edited'").await;
    refused("DELETE FROM stock_entries").await;
}

#[laravel::test]
async fn stock_deltas_follow_their_type(_app: Application) {
    let fx = fx().await;
    let p = fx.product.id;
    for (columns, values) in [
        ("type, delta", "'opening', 0"),
        ("type, delta", "'stock_in', 1"),
        ("type, delta, counted, expected", "'count', -2, 3, 5"),
        ("type, delta, reason", "'write_off', -1, 'damaged'"),
        (
            "type, delta, reason, note",
            "'write_off', -1, 'other', 'spilled'",
        ),
    ] {
        accepted(&entry(&fx, p, columns, values)).await;
    }
    for (columns, values) in [
        ("type, delta", "'opening', -1"),
        ("type, delta", "'stock_in', 0"),
        ("type, delta", "'stock_in', -3"),
        ("type, delta, reason", "'write_off', 2, 'damaged'"),
        ("type, delta", "'write_off', -1"),
        ("type, delta, reason", "'write_off', -1, 'other'"),
        ("type, delta, reason", "'stock_in', 1, 'damaged'"),
        ("type, delta, counted, expected", "'count', 1, 3, 5"),
        ("type, delta, counted, expected", "'count', -6, -1, 5"),
        ("type, delta", "'count', 0"),
        ("type, delta, counted, expected", "'stock_in', 2, 3, 1"),
        ("type, delta", "'sold', -1"),
        ("type, delta", "'voided_back', 1"),
        ("type, delta", "'shrink', -1"),
        (
            "type, delta, submit_key",
            "'stock_in', 1, 'abcdefghijklmnopq'",
        ),
        (
            "type, delta, submit_key, line_no",
            "'stock_in', 1, 'short', 1",
        ),
    ] {
        refused(&entry(&fx, p, columns, values)).await;
    }
}

#[laravel::test]
async fn stock_is_kept_for_products_only(_app: Application) {
    let fx = fx().await;
    refused(&entry(&fx, fx.service.id, "type, delta", "'stock_in', 1")).await;
}

#[laravel::test]
async fn one_submission_line_is_stored_once(_app: Application) {
    let fx = fx().await;
    let line = entry(
        &fx,
        fx.product.id,
        "type, delta, submit_key, line_no",
        "'stock_in', 1, 'abcdefghijklmnopq', 1",
    );
    accepted(&line).await;
    refused(&line).await;
}

#[laravel::test]
async fn a_reversal_undoes_one_allowed_entry_exactly_once(_app: Application) {
    let fx = fx().await;
    let p = fx.product.id;
    let delivery = uuid7();
    accepted(&format!(
        "INSERT INTO stock_entries (id, shop_id, item_id, recorded_by, ts_ms, arrived_ms, type, delta)
         VALUES ('{delivery}', '{}', '{p}', '{}', 1, 1, 'stock_in', 4)",
        fx.shop.id, fx.owner.id
    ))
    .await;
    let reversal = |delta: i64, note: &str| {
        entry(
            &fx,
            p,
            "type, delta, reverses_id, note",
            &format!("'reversal', {delta}, '{delivery}', {note}"),
        )
    };
    refused(&reversal(-3, "'typo'")).await;
    refused(&reversal(4, "'typo'")).await;
    refused(&reversal(-4, "NULL")).await;
    accepted(&reversal(-4, "'typo'")).await;
    refused(&reversal(-4, "'twice'")).await;
}

#[laravel::test]
async fn phones_keep_everything_but_contact_and_one_revocation(_app: Application) {
    let fx = fx().await;
    let (id, owner) = (fx.phone.id, fx.owner.id);
    accepted(&format!(
        "UPDATE phones SET last_seen_ms = 5, app_version = 2 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phones SET name = 'Other' WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phones SET token_hash = '{}' WHERE id = '{id}'",
        "0".repeat(64)
    ))
    .await;
    refused(&format!(
        "UPDATE phones SET revoked_ms = enrolled_ms WHERE id = '{id}'"
    ))
    .await;
    refused(&format!("DELETE FROM phones WHERE id = '{id}'")).await;
    accepted(&format!(
        "UPDATE phones SET revoked_by = '{owner}', revoked_ms = enrolled_ms WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phones SET revoked_ms = revoked_ms + 1 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phones SET revoked_by = NULL, revoked_ms = NULL WHERE id = '{id}'"
    ))
    .await;
}

#[laravel::test]
async fn live_phone_names_are_unique_per_shop(_app: Application) {
    let fx = fx().await;
    let insert = |name: &str| {
        format!(
            "INSERT INTO phones (id, shop_id, name, token_hash, enrolled_by, enrolled_ms)
             VALUES ('{}', '{}', '{name}', '{}', '{}', 1)",
            uuid7(),
            fx.shop.id,
            laravel::str::random(64).to_lowercase(),
            fx.owner.id
        )
    };
    refused(&insert(&fx.phone.name)).await;
    accepted(&format!(
        "UPDATE phones SET revoked_by = '{}', revoked_ms = enrolled_ms WHERE id = '{}'",
        fx.owner.id, fx.phone.id
    ))
    .await;
    accepted(&insert(&fx.phone.name)).await;
}

#[laravel::test]
async fn an_enrolment_code_expires_in_ten_minutes_and_is_used_once(_app: Application) {
    let fx = fx().await;
    let id = uuid7();
    let insert = |id: Uuid, expires: i64| {
        format!(
            "INSERT INTO enrolment_codes (id, shop_id, code_hash, phone_name, created_by,
             created_ms, expires_ms) VALUES ('{id}', '{}', '{}', 'Counter', '{}', 1000, {expires})",
            fx.shop.id,
            laravel::str::random(64).to_lowercase(),
            fx.owner.id
        )
    };
    refused(&insert(uuid7(), 1000 + 3_600_000)).await;
    accepted(&insert(id, 1000 + 600_000)).await;
    refused(&format!(
        "UPDATE enrolment_codes SET used_ms = 2000 WHERE id = '{id}'"
    ))
    .await;
    let used = format!(
        "UPDATE enrolment_codes SET used_ms = 2000, used_phone_id = '{}' WHERE id = '{id}'",
        fx.phone.id
    );
    accepted(&used).await;
    refused(&used).await;
}

#[laravel::test]
async fn an_ended_phone_session_never_reopens(_app: Application) {
    let fx = fx().await;
    let id = uuid7();
    accepted(&format!(
        "INSERT INTO phone_sessions (id, shop_id, phone_id, user_id, token_hash, started_ms,
         last_active_ms) VALUES ('{id}', '{}', '{}', '{}', '{}', 1, 1)",
        fx.shop.id,
        fx.phone.id,
        fx.owner.id,
        "a".repeat(64)
    ))
    .await;
    accepted(&format!(
        "UPDATE phone_sessions SET last_active_ms = 9 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phone_sessions SET ended_ms = 10 WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phone_sessions SET ended_ms = 10, end_reason = 'bored' WHERE id = '{id}'"
    ))
    .await;
    accepted(&format!(
        "UPDATE phone_sessions SET ended_ms = 10, end_reason = 'signed_out' WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phone_sessions SET ended_ms = NULL, end_reason = NULL WHERE id = '{id}'"
    ))
    .await;
    refused(&format!(
        "UPDATE phone_sessions SET last_active_ms = 11 WHERE id = '{id}'"
    ))
    .await;
}

#[laravel::test]
async fn products_carry_a_unit_and_only_products_a_low_level(_app: Application) {
    let fx = fx().await;
    let insert = |kind: &str, unit: &str, low: &str| {
        // 016: a product or service has a picture.
        let (icon, colour) = match kind {
            "product" | "service" => ("'soap'", "0"),
            _ => ("NULL", "NULL"),
        };
        format!(
            "INSERT INTO catalogue_items
               (id, shop_id, name, kind, unit, low_stock, icon, colour, created_ms)
             VALUES ('{}', '{}', '{}', '{kind}', {unit}, {low}, {icon}, {colour}, 1)",
            uuid7(),
            fx.shop.id,
            laravel::str::random(12)
        )
    };
    accepted(&insert("product", "'bottle'", "3")).await;
    accepted(&insert("service", "NULL", "NULL")).await;
    refused(&insert("product", "NULL", "NULL")).await;
    refused(&insert("service", "'bag'", "NULL")).await;
    refused(&insert("service", "NULL", "2")).await;
    refused(&insert("product", "'bottle'", "-1")).await;
    refused(&insert("other", "NULL", "NULL")).await;
    let id = fx.product.id;
    refused(&format!(
        "UPDATE catalogue_items SET kind = 'service', unit = NULL WHERE id = '{id}'"
    ))
    .await;
    accepted(&format!(
        "UPDATE catalogue_items SET unit = 'pack', low_stock = 5 WHERE id = '{id}'"
    ))
    .await;
}
