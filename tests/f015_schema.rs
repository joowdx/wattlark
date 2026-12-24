//! 015 data-model.md: what the database itself refuses about payment methods, their codes, the
//! totals of a closed shift, receipt photos, and how a sale says it was paid.

mod f003_common;

use app::models::{Shift, Shop, User};
use f003_common::ledger::{refused, run};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

const HASH: &str = "'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'";

type Values = Vec<(&'static str, String)>;

/// Two shops of one owner; the first has the method `bpi`, which has a code and asks for a
/// reference.
struct Rows {
    owner: User,
    shop: Shop,
    other: Shop,
    shift: Shift,
    bpi: Method,
}

struct Method {
    id: Uuid,
    code: Uuid,
    version: Uuid,
}

fn quoted(value: impl std::fmt::Display) -> String {
    format!("'{value}'")
}

/// `INSERT` of `row` with `changes` in place of its values.
fn insert(table: &str, row: &Values, changes: &[(&str, &str)]) -> String {
    let mut row: Vec<(&str, String)> = row.clone();
    for (column, value) in changes {
        row.retain(|(c, _)| c != column);
        row.push((column, (*value).to_owned()));
    }
    let (columns, values): (Vec<_>, Vec<_>) = row.into_iter().unzip();
    format!(
        "INSERT INTO {table} ({}) VALUES ({})",
        columns.join(", "),
        values.join(", ")
    )
}

async fn accepted(sql: &str) {
    if let Err(error) = run(sql).await {
        panic!("the database refused: {sql}\n{error}");
    }
}

async fn rows() -> Rows {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let other = Shop::factory().create().await.unwrap();
    let shift = Shift::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    let bpi = method(&shop, &owner, "BPI").await;
    Rows {
        owner,
        shop,
        other,
        shift,
        bpi,
    }
}

/// A method with a code and one version, which is current.
async fn method(shop: &Shop, owner: &User, name: &str) -> Method {
    let (id, code, version) = (uuid7(), uuid7(), uuid7());
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("created_ms", "1".to_owned()),
    ];
    accepted(&insert("payment_methods", &row, &[])).await;
    accepted(&insert(
        "payment_codes",
        &code_row(shop, owner, id, code),
        &[],
    ))
    .await;
    let row = version_row(shop, owner, id, version, name);
    let quoted_code = quoted(code);
    let with_code = [("code_id", quoted_code.as_str()), ("number", "NULL")];
    accepted(&insert("payment_method_versions", &row, &with_code)).await;
    Method { id, code, version }
}

fn code_row(shop: &Shop, owner: &User, method: Uuid, id: Uuid) -> Values {
    vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("method_id", quoted(method)),
        ("content", "'000201'".to_owned()),
        ("kind", "'personal'".to_owned()),
        ("bank_id", "'BOPIPHMMXXX'".to_owned()),
        ("account", "'1/2'".to_owned()),
        ("account_name", "NULL".to_owned()),
        ("added_by", quoted(owner.id)),
        ("added_ms", "1".to_owned()),
    ]
}

/// A version from 10 ms on with a number in place of a code.
fn version_row(shop: &Shop, owner: &User, method: Uuid, id: Uuid, name: &str) -> Values {
    vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("method_id", quoted(method)),
        ("name", quoted(name)),
        ("number", "'0917 555 0123'".to_owned()),
        ("active", "1".to_owned()),
        ("asks_reference", "1".to_owned()),
        ("from_ms", "10".to_owned()),
        ("set_by", quoted(owner.id)),
    ]
}

impl Rows {
    fn code(&self, changes: &[(&str, &str)]) -> String {
        let row = code_row(&self.shop, &self.owner, self.bpi.id, uuid7());
        insert("payment_codes", &row, changes)
    }

    /// A version of `BPI` that is no longer current, so any number can stand beside each other.
    fn version(&self, changes: &[(&str, &str)]) -> String {
        let mut row = version_row(&self.shop, &self.owner, self.bpi.id, uuid7(), "BPI");
        row.push(("superseded_ms", "20".to_owned()));
        insert("payment_method_versions", &row, changes)
    }

    /// Such a version with a code of the method.
    fn coded(&self, changes: &[(&str, &str)]) -> String {
        let code = quoted(self.bpi.code);
        let with_code = [("code_id", code.as_str()), ("number", "NULL")];
        self.version(&[&with_code, changes].concat())
    }

    /// A sale paid by `BPI` with a typed reference.
    fn sale(&self, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("shift_id", quoted(self.shift.id)),
            ("recorded_by", quoted(self.owner.id)),
            ("ts_ms", "1".to_owned()),
            ("arrived_ms", "1".to_owned()),
            ("total_minor", "100".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
            ("payment", "'method'".to_owned()),
            ("payment_version_id", quoted(self.bpi.version)),
            ("payment_ref", "'REF001'".to_owned()),
            ("ref_source", "'typed'".to_owned()),
        ];
        insert("sales", &row, changes)
    }

    fn total(&self, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("shift_id", quoted(self.shift.id)),
            ("method_id", quoted(self.bpi.id)),
            ("name", "'BPI'".to_owned()),
            ("total_minor", "100".to_owned()),
        ];
        insert("shift_method_totals", &row, changes)
    }

    fn photo(&self, sale: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("sale_id", quoted(sale)),
            ("shop_id", quoted(self.shop.id)),
            ("path", "'a.jpg'".to_owned()),
            ("bytes", "10".to_owned()),
            ("arrived_ms", "5".to_owned()),
        ];
        insert("receipt_photos", &row, changes)
    }
}

const CASH: [(&str, &str); 4] = [
    ("payment", "'cash'"),
    ("payment_version_id", "NULL"),
    ("payment_ref", "NULL"),
    ("ref_source", "NULL"),
];

fn with<'a>(base: &[(&'a str, &'a str)], more: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    base.iter().chain(more).copied().collect()
}

#[laravel::test]
async fn f015_schema_a_method_and_its_codes_stay_as_they_are(_app: Application) {
    let r = rows().await;
    refused("UPDATE payment_methods SET created_ms = 2").await;
    refused("DELETE FROM payment_methods").await;
    refused("UPDATE payment_codes SET account_name = 'X'").await;
    refused("DELETE FROM payment_codes").await;

    accepted(&r.code(&[])).await;
    let longest = quoted("x".repeat(512));
    let too_long = quoted("x".repeat(513));
    accepted(&r.code(&[("content", &longest)])).await;
    refused(&r.code(&[("content", &too_long)])).await;
    refused(&r.code(&[("content", "''")])).await;
    accepted(&r.code(&[("kind", "'business'")])).await;
    refused(&r.code(&[("kind", "'wallet'")])).await;
    for required in ["bank_id", "account", "added_by", "added_ms"] {
        refused(&r.code(&[(required, "NULL")])).await;
    }
    refused(&r.code(&[("shop_id", &quoted(r.other.id))])).await;
}

#[laravel::test]
async fn f015_schema_a_version_has_a_name_and_details_that_go_with_its_code(_app: Application) {
    let r = rows().await;
    accepted(&r.version(&[])).await;
    accepted(&r.version(&[("name", &quoted("x".repeat(40)))])).await;
    let too_long = quoted("x".repeat(41));
    for name in ["''", "' BPI'", "'BPI '", "NULL", &too_long] {
        refused(&r.version(&[("name", name)])).await;
    }
    refused(&r.version(&[("active", "2")])).await;
    refused(&r.version(&[("asks_reference", "2")])).await;

    for (column, good, bad) in [
        ("full_name", "'Juan Dela Cruz'", "''"),
        ("takes_amount", "0", "2"),
    ] {
        accepted(&r.coded(&[(column, good)])).await;
        refused(&r.coded(&[(column, bad)])).await;
        // Only with a code.
        refused(&r.version(&[(column, good)])).await;
    }
    let long = quoted("x".repeat(61));
    refused(&r.coded(&[("full_name", &long)])).await;
    refused(&r.version(&[("superseded_ms", "9")])).await;
    refused(&r.version(&[("set_by", "NULL")])).await;
}

#[laravel::test]
async fn f015_schema_a_version_has_a_code_or_a_number_but_never_both(_app: Application) {
    let r = rows().await;
    accepted(&r.version(&[])).await;
    accepted(&r.coded(&[])).await;
    refused(&r.version(&[("number", "NULL")])).await;
    refused(&r.coded(&[("number", "'0917 555 0123'")])).await;

    let (longest, too_long) = (quoted("1".repeat(60)), quoted("1".repeat(61)));
    accepted(&r.version(&[("number", "'1234'")])).await;
    accepted(&r.version(&[("number", &longest)])).await;
    refused(&r.version(&[("number", "'123'")])).await;
    refused(&r.version(&[("number", &too_long)])).await;
}

#[laravel::test]
async fn f015_schema_two_methods_can_have_the_same_number(_app: Application) {
    let r = rows().await;
    for name in ["Maya", "Card"] {
        let (id, version) = (uuid7(), uuid7());
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(r.shop.id)),
            ("created_ms", "1".to_owned()),
        ];
        accepted(&insert("payment_methods", &row, &[])).await;
        let row = version_row(&r.shop, &r.owner, id, version, name);
        accepted(&insert("payment_method_versions", &row, &[])).await;
    }
}

#[laravel::test]
async fn f015_schema_a_stored_number_cannot_change(_app: Application) {
    let r = rows().await;
    // The code's version has ended, so only the one with a number is left to change.
    accepted("UPDATE payment_method_versions SET superseded_ms = 30").await;
    accepted(&r.version(&[("superseded_ms", "NULL"), ("from_ms", "30")])).await;
    let current = "WHERE superseded_ms IS NULL";
    refused(&format!(
        "UPDATE payment_method_versions SET superseded_ms = 40, number = '0917 555 0124' {current}"
    ))
    .await;
    accepted(&format!(
        "UPDATE payment_method_versions SET superseded_ms = 40 {current}"
    ))
    .await;
}

#[laravel::test]
async fn f015_schema_a_version_stays_with_its_method_and_shop(_app: Application) {
    let r = rows().await;
    let card = method(&r.shop, &r.owner, "Card").await;
    let other = method(&r.other, &r.owner, "BPI").await;
    refused(&r.coded(&[("code_id", &quoted(card.code))])).await;
    refused(&r.coded(&[("code_id", &quoted(other.code))])).await;
    refused(&r.version(&[("method_id", &quoted(other.id))])).await;
    refused(&r.version(&[("shop_id", &quoted(r.other.id))])).await;
}

#[laravel::test]
async fn f015_schema_one_version_is_current_and_ends_once(_app: Application) {
    let r = rows().await;
    let next = r.version(&[("superseded_ms", "NULL"), ("from_ms", "30")]);
    refused(&next).await;
    refused("UPDATE payment_method_versions SET name = 'GCash'").await;
    refused("UPDATE payment_method_versions SET superseded_ms = 30, active = 0").await;
    accepted("UPDATE payment_method_versions SET superseded_ms = 30").await;
    refused("UPDATE payment_method_versions SET superseded_ms = 40").await;
    refused("UPDATE payment_method_versions SET superseded_ms = NULL").await;
    refused("DELETE FROM payment_method_versions").await;
    accepted(&next).await;
}

#[laravel::test]
async fn f015_schema_a_current_name_is_used_once_in_a_shop(_app: Application) {
    let r = rows().await;
    let card = method(&r.shop, &r.owner, "Card").await;
    method(&r.other, &r.owner, "BPI").await;
    let end = format!(
        "UPDATE payment_method_versions SET superseded_ms = 30 WHERE id = '{}'",
        card.version
    );
    accepted(&end).await;
    let card_id = quoted(card.id);
    let named = |name| {
        r.version(&[
            ("method_id", &card_id),
            ("superseded_ms", "NULL"),
            ("active", "0"),
            ("name", name),
        ])
    };
    refused(&named("'bpi'")).await;
    accepted(&named("'Card'")).await;
}

#[laravel::test]
async fn f015_schema_a_sale_names_a_version_exactly_when_not_cash(_app: Application) {
    let r = rows().await;
    let version = quoted(r.bpi.version);
    accepted(&r.sale(&[])).await;
    accepted(&r.sale(&CASH)).await;
    refused(&r.sale(&[("payment", "'gcash'")])).await;
    refused(&r.sale(&[("payment_version_id", "NULL")])).await;
    refused(&r.sale(&with(&CASH, &[("payment_version_id", &version)]))).await;
    let elsewhere = method(&r.other, &r.owner, "BPI").await;
    refused(&r.sale(&[("payment_version_id", &quoted(elsewhere.version))])).await;
}

#[laravel::test]
async fn f015_schema_a_reference_says_where_it_came_from(_app: Application) {
    let r = rows().await;
    let photo = ("photo_sha256", HASH);
    let corrected = ("ref_source", "'corrected'");
    accepted(&r.sale(&[("payment_ref", "NULL"), ("ref_source", "NULL")])).await;
    refused(&r.sale(&[("payment_ref", "NULL")])).await;
    refused(&r.sale(&[("ref_source", "NULL")])).await;
    refused(&r.sale(&[("ref_source", "'guessed'")])).await;
    let paid = [("payment_ref", "'REF001'"), ("ref_source", "'typed'")];
    refused(&r.sale(&with(&CASH, &paid))).await;

    accepted(&r.sale(&[("ref_source", "'read'"), photo])).await;
    refused(&r.sale(&[("ref_source", "'read'")])).await;
    refused(&r.sale(&[("ref_source", "'read'"), photo, ("ref_read", "'REF002'")])).await;
    accepted(&r.sale(&[corrected, photo, ("ref_read", "'REF002'")])).await;
    refused(&r.sale(&[corrected, photo])).await;
    refused(&r.sale(&[corrected, ("ref_read", "'REF002'")])).await;
    let too_long = quoted("x".repeat(65));
    for read in ["''", &too_long] {
        refused(&r.sale(&[corrected, photo, ("ref_read", read)])).await;
    }
}

#[laravel::test]
async fn f015_schema_a_photo_needs_a_method_that_asks_for_a_reference(_app: Application) {
    let r = rows().await;
    let (photo, amount) = (("photo_sha256", HASH), ("amount_read_minor", "0"));
    accepted(&r.sale(&[photo])).await;
    accepted(&r.sale(&[photo, amount])).await;
    refused(&r.sale(&[amount])).await;
    refused(&r.sale(&[photo, ("amount_read_minor", "-1")])).await;
    refused(&r.sale(&[("photo_sha256", "'aa'")])).await;
    refused(&r.sale(&with(&CASH, &[photo]))).await;

    let quiet = uuid7();
    let id = quoted(quiet);
    accepted(&r.version(&[("id", &id), ("asks_reference", "0")])).await;
    let paid = [
        ("payment_version_id", id.as_str()),
        ("payment_ref", "NULL"),
        ("ref_source", "NULL"),
    ];
    accepted(&r.sale(&paid)).await;
    refused(&r.sale(&with(&paid, &[photo]))).await;
}

#[laravel::test]
async fn f015_schema_a_closed_shift_keeps_one_total_for_each_method(_app: Application) {
    let r = rows().await;
    let columns = run("SELECT gcash_minor FROM shifts").await;
    assert!(columns.is_err(), "shifts still have a fixed total");
    refused(&r.total(&[("total_minor", "0")])).await;
    refused(&r.total(&[("name", "''")])).await;
    refused(&r.total(&[("shop_id", &quoted(r.other.id))])).await;
    accepted(&r.total(&[])).await;
    refused(&r.total(&[])).await;
    let elsewhere = method(&r.other, &r.owner, "Card").await;
    refused(&r.total(&[("method_id", &quoted(elsewhere.id))])).await;
    refused("UPDATE shift_method_totals SET total_minor = 200").await;
    refused("DELETE FROM shift_method_totals").await;
}

#[laravel::test]
async fn f015_schema_a_photo_is_kept_once_and_erased_once(_app: Application) {
    let r = rows().await;
    let sale = uuid7();
    accepted(&r.sale(&[("id", &quoted(sale)), ("photo_sha256", HASH)])).await;
    refused(&r.photo(uuid7(), &[])).await;
    refused(&r.photo(sale, &[("shop_id", &quoted(r.other.id))])).await;
    refused(&r.photo(sale, &[("bytes", "0")])).await;
    refused(&r.photo(sale, &[("path", "''")])).await;
    accepted(&r.photo(sale, &[])).await;
    refused(&r.photo(sale, &[])).await;
    refused("UPDATE receipt_photos SET path = 'b.jpg'").await;
    refused("UPDATE receipt_photos SET erased_ms = 4").await;
    refused("UPDATE receipt_photos SET erased_ms = 9, bytes = 1").await;
    accepted("UPDATE receipt_photos SET erased_ms = 9").await;
    refused("UPDATE receipt_photos SET erased_ms = 10").await;
    refused("UPDATE receipt_photos SET erased_ms = NULL").await;
    refused("DELETE FROM receipt_photos").await;
}

#[laravel::test]
async fn f015_schema_the_history_knows_payment_methods(_app: Application) {
    let r = rows().await;
    let entry = |entity: &str, action: &str| {
        format!(
            "INSERT INTO audit_log (id, ts_ms, actor_user_id, shop_id, entity, entity_id, action,
                                    data, prev_hash, hash)
             VALUES ('{}', 1, '{}', '{}', '{entity}', '{}', '{action}', '{{}}',
                     COALESCE((SELECT hash FROM audit_log ORDER BY rowid DESC LIMIT 1),
                              zeroblob(32)),
                     randomblob(32))",
            uuid7(),
            r.owner.id,
            r.shop.id,
            uuid7()
        )
    };
    accepted(&entry("payment_method", "create")).await;
    accepted(&entry("payment_method", "delete")).await;
    refused(&entry("payment", "create")).await;
    refused(&entry("payment_method", "remove")).await;
}
