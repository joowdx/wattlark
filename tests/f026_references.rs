//! 026 research R5: one number, however it is spaced or written. The app reads the same examples.

use crate::f014_common;

use std::fs;

use app::models::{LaterPayment, RefSource, Sale};
use app::support::reference;
use f014_common::floor;
use f014_common::money::by_reference;
use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Valid {
    text: String,
    key: String,
}

#[derive(Deserialize)]
struct Examples {
    valid: Vec<Valid>,
    invalid: Vec<String>,
    same: Vec<[String; 2]>,
    different: Vec<[String; 2]>,
}

fn examples() -> Examples {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/references.json"
    );
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn f026_as6_7_a_number_is_taken_with_spaces_and_hyphens() {
    let examples = examples();
    for Valid { text, key } in &examples.valid {
        assert_eq!(reference::valid(text), Some(text.trim()), "{text}");
        assert_eq!(&reference::key(text), key, "{text}");
    }
    for text in &examples.invalid {
        assert_eq!(reference::valid(text), None, "{text}");
    }
    for [one, other] in &examples.same {
        assert_eq!(reference::key(one), reference::key(other));
    }
    for [one, other] in &examples.different {
        assert_ne!(reference::key(one), reference::key(other));
    }
}

#[laravel::test]
async fn f026_sc004_the_database_compares_as_the_server_does(_app: Application) {
    for Valid { text, key } in examples().valid {
        let sql = format!("SELECT {}", reference::key_sql(&format!("'{text}'")));
        let found: Vec<(String,)> = db::default_connection()
            .unwrap()
            .query(AssertSqlSafe(sql))
            .select_as()
            .await
            .unwrap();
        assert_eq!(found[0].0, key, "{text}");
    }
}

/// The database looks a number up by its index, not by reading every payment.
#[laravel::test]
async fn f026_sc004_a_number_is_found_by_its_index(_app: Application) {
    for (table, index) in [
        ("sales", "sales_shop_reference_key"),
        ("later_payments", "later_payments_shop_reference_key"),
    ] {
        let sql = format!(
            "EXPLAIN QUERY PLAN SELECT id FROM {table} WHERE shop_id = 'x' AND {} = 'ABC123'",
            reference::key_sql("payment_ref")
        );
        let plan: Vec<(i64, i64, i64, String)> = db::default_connection()
            .unwrap()
            .query(AssertSqlSafe(sql))
            .select_as()
            .await
            .unwrap();
        assert!(
            plan.iter().any(|(.., step)| step.contains(index)),
            "{plan:?}"
        );
    }
}

#[laravel::test]
async fn f026_sc004_a_number_pays_one_sale_however_it_is_written(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let first = floor.sell_later(Some(&shift), 1, 0).await;
    let second = floor.sell_later(Some(&shift), 1, 0).await;
    let gcash = floor.p.gcash.id;
    let ana = &floor.p.ana;
    let taken = floor.takes(ana, &shift, &first, by_reference(gcash, " 1234 abc-5678 "));
    assert_eq!(
        taken.await.unwrap().payment_ref.as_deref(),
        Some("1234 abc-5678")
    );

    for same in ["1234ABC5678", "1234-abc 5678", "1234 abc-5678"] {
        let form = json!({ "payment": "method", "version_id": gcash, "reference": same });
        let page = floor.pays(&second, Some(&shift), form).await;
        assert!(page.prop("errors.reference").is_some(), "{same}");
    }
    assert_eq!(LaterPayment::query().count().await.unwrap(), 1);
}

/// 026 research R5: what was only spaced differently was not corrected.
#[test]
fn f026_as6_7_a_number_spaced_differently_was_read() {
    use app::actions::sale_payments::NewReference;
    let read = |text: &str| Some(text.to_owned());
    let of = |number: &str| {
        NewReference::new(
            number.to_owned(),
            RefSource::Corrected,
            read("1234 5678 9012"),
        )
    };
    let same = of("123456789012");
    assert_eq!((same.source, same.read), (RefSource::Read, None));
    let other = of("123456789013");
    assert_eq!(other.source, RefSource::Corrected);
    assert_eq!(other.read, read("1234 5678 9012"));
}

#[laravel::test]
async fn f026_as6_7_a_sale_keeps_the_number_as_it_was_typed(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let mut sale = floor.new_sale(1, 0, None);
    sale.payment = by_reference(floor.p.gcash.id, " gc 2026-12 ");
    let place = app::actions::places::Place::Shift(&shift);
    let made = app::actions::Made::at(floor.now());
    let sale = app::actions::sales::record(&floor.p.ana, place, sale, None, &made);
    assert_eq!(
        sale.await.unwrap().payment_ref.as_deref(),
        Some("gc 2026-12")
    );
    assert_eq!(Sale::query().count().await.unwrap(), 1);
}
