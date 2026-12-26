//! 026 US5: what the app read from a receipt is stored with its payment, and never refuses it
//! (contracts/attendant-api.md, records `sale` and `payment`).

mod f014_tablet;
mod f015_photos;
#[path = "f026_common/old_shop.rs"]
mod old_shop;

use app::models::{AuditEntry, ChainStatus, LaterPayment, ReceiptDetail, ReceiptState, Sale};
use app::services::payment_rows::{PaymentRow, PaymentRows, newest_first};
use app::services::sales_ledger;
use f014_tablet::f010::f003::ledger::{audit_catalogue, run};
use f014_tablet::f013 as f013_common;
use f014_tablet::f013::by_gcash;
use f014_tablet::*;
use f015_photos::{photo, read_from, sha};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn receipt() -> Value {
    json!({
        "reference": "7AD1 40EC B92F", "instapay": "305917",
        "day": "2026-12-27", "time": "10:32",
        "account": "********4471", "account_name": "L*** S.",
        "fee_minor": 1_500, "state": "complete",
    })
}

/// A sale of the kit's sachets by GCash whose photo said `receipt`.
fn sale_with(kit: &Kit, receipt: Value) -> Value {
    let mut sale = read_from(kit, &kit.pos.gcash, &photo(1));
    sale["photo"]["receipt"] = receipt;
    sale
}

/// [`hour`], with the history of what the shop sells and is paid by.
async fn start(app: &Application) -> (Kit, Signed, i64) {
    let (kit, ana, from) = hour(app).await;
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    (kit, ana, from)
}

/// The details kept of a sale in a new shift whose photo said `receipt`.
async fn kept(app: &Application, receipt: Value) -> Option<ReceiptDetail> {
    let (kit, ana, from) = start(app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale_with(&kit, receipt)),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored", "stored"]);
    assert_eq!(sales_ledger::check().await.unwrap(), None);
    ReceiptDetail::query().first().await.unwrap()
}

/// The entry data of the record of `entity`.
async fn told(entity: &str) -> Value {
    let entries = AuditEntry::query()
        .filter(AuditEntry::entity.eq(entity.to_owned()))
        .filter(AuditEntry::action.eq("record".to_owned()))
        .order_by(AuditEntry::ts_ms.desc());
    entries.first_or_fail().await.unwrap().data_json()
}

#[laravel::test]
async fn f026_as5_1_the_details_are_stored_with_a_sale(app: Application) {
    let detail = kept(&app, receipt()).await.unwrap();
    let sale = Sale::query().first_or_fail().await.unwrap();
    assert_eq!((detail.sale_id, detail.payment_id), (sale.id, None));
    assert_eq!(detail.shop_id, sale.shop_id);
    assert_eq!(detail.reference.as_deref(), Some("7AD1 40EC B92F"));
    assert_eq!(detail.instapay.as_deref(), Some("305917"));
    assert_eq!(detail.instapay_key.as_deref(), Some("305917"));
    assert_eq!(detail.read_day.as_deref(), Some("2026-12-27"));
    assert_eq!(detail.read_time.as_deref(), Some("10:32"));
    assert_eq!(detail.account.as_deref(), Some("********4471"));
    assert_eq!(detail.account_name.as_deref(), Some("L*** S."));
    assert_eq!(detail.fee_minor, Some(1_500));
    assert_eq!(detail.state, Some(ReceiptState::Complete));
    assert_eq!(
        told("sale").await["receipt"],
        sales_ledger::receipt_data(&detail)
    );
}

#[laravel::test]
async fn f026_as5_1_the_details_are_stored_with_a_later_payment(app: Application) {
    let (kit, ana, from) = start(&app).await;
    let mut payment = paid(2, 1);
    by_gcash(&kit, &mut payment, "7AD1 40EC B92F");
    payment["reference"]["source"] = json!("read");
    payment["photo"] = json!({ "sha256": sha(&photo(1)), "receipt": receipt() });
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
        ana.record(3, "payment", from + 2 * MINUTE, payment),
    ];
    // Sent again, it is stored once.
    for _ in 0..2 {
        assert_eq!(outcomes(&app, &sent).await, ["stored"; 3]);
    }
    let details = ReceiptDetail::query().get().await.unwrap();
    let [detail] = details.as_slice() else {
        panic!("{details:?}");
    };
    let payment = LaterPayment::query().first_or_fail().await.unwrap();
    assert_eq!(detail.payment_id, Some(payment.id));
    assert_eq!(detail.sale_id, payment.sale_id);
    assert_eq!(
        told("payment").await["receipt"],
        sales_ledger::receipt_data(detail)
    );
    assert_eq!(told("sale").await.get("receipt"), None);
    assert_eq!(sales_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f026_as5_2_what_breaks_its_rule_is_dropped(app: Application) {
    let sent = json!({
        "reference": "  ", "instapay": "none", "day": "2026-02-30", "time": "10:32",
        "account": "1".repeat(65), "account_name": " L*** S. ", "fee_minor": -1,
        "state": "reversed", "unknown": 7,
    });
    let detail = kept(&app, sent).await.unwrap();
    let mut left = sales_ledger::receipt_data(&detail);
    left.as_object_mut().unwrap().retain(|_, v| !v.is_null());
    assert_eq!(left, json!({ "account_name": "L*** S." }));
}

#[laravel::test]
async fn f026_as5_2_each_rule(app: Application) {
    let (kit, ana, from) = start(&app).await;
    let mut sent = vec![ana.record(1, "shift_open", from, opening())];
    let long = |n: usize| "é".repeat(n);
    // What was sent for one field, and whether it is kept.
    let cases = [
        (json!({ "reference": long(64) }), true),
        (json!({ "reference": long(65) }), false),
        (json!({ "account_name": long(100) }), true),
        (json!({ "account_name": long(101) }), false),
        (json!({ "time": "10:32" }), false),
        (json!({ "day": "2026-12-27" }), true),
        (json!({ "day": "27/12/2026" }), false),
        (json!({ "fee_minor": 0 }), true),
        (json!({ "fee_minor": 1.5 }), false),
        (json!({ "fee_minor": "15" }), false),
        (json!({ "state": "failed" }), true),
        (json!({ "instapay": 305_917 }), false),
        (json!("text"), false),
        (json!([]), false),
        (json!({}), false),
        (Value::Null, false),
    ];
    for (no, (receipt, _)) in (2..).zip(&cases) {
        let mut sale = sale_with(&kit, receipt.clone());
        sale["reference"]["number"] = json!(format!("REF{no:06}"));
        sent.push(ana.record(no, "sale", from + no, sale));
    }
    assert_eq!(outcomes(&app, &sent).await, vec!["stored"; sent.len()]);
    let sales = Sale::query().order_by(Sale::ts_ms).get().await.unwrap();
    for (sale, (receipt, stored)) in sales.iter().zip(&cases) {
        let detail = ReceiptDetail::query().filter(ReceiptDetail::sale_id.eq(sale.id));
        assert_eq!(detail.exists().await.unwrap(), *stored, "{receipt}");
    }
    assert_eq!(sales_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f026_as5_2_a_time_that_is_none_leaves_its_day(app: Application) {
    let sent = json!({ "day": "2026-12-27", "time": "24:00" });
    let detail = kept(&app, sent).await.unwrap();
    assert_eq!(detail.read_day.as_deref(), Some("2026-12-27"));
    assert_eq!(detail.read_time, None);
}

#[laravel::test]
async fn f026_as5_3_only_an_instapay_number(app: Application) {
    let (kit, ana, from) = start(&app).await;
    let mut sale = sale_with(&kit, json!({ "instapay": "InstaPay 0012305917" }));
    sale["reference"]["number"] = json!("0012305917");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored", "stored"]);
    let sale = Sale::query().first_or_fail().await.unwrap();
    assert_eq!(sale.payment_ref.as_deref(), Some("0012305917"));
    let detail = ReceiptDetail::query().first_or_fail().await.unwrap();
    assert_eq!(detail.reference, None);
    assert_eq!(detail.instapay.as_deref(), Some("InstaPay 0012305917"));
    assert_eq!(detail.instapay_key.as_deref(), Some("305917"));
}

#[laravel::test]
async fn f026_as5_7_the_details_are_here_before_the_photo(app: Application) {
    kept(&app, receipt()).await.unwrap();
    let sale = Sale::query().first_or_fail().await.unwrap();
    let payments = PaymentRows::of(sale.shop_id).await.unwrap();
    let rows: Vec<PaymentRow> = newest_first(payments.query()).get().await.unwrap();
    assert_eq!(rows[0].instapay.as_deref(), Some("305917"));
    let photos = app::models::ReceiptPhoto::query().count().await.unwrap();
    assert_eq!(photos, 0);
}

#[laravel::test]
async fn f026_as5_9_an_older_app_and_a_typed_number_have_none(app: Application) {
    let (kit, ana, from) = start(&app).await;
    let mut typed = f013_common::sachets(&kit, 1);
    by_gcash(&kit, &mut typed, "REF000002");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        f015_photos::sale_record(&kit, &ana, from, &photo(1)),
        ana.record(3, "sale", from + 2 * MINUTE, typed),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 3]);
    assert!(!ReceiptDetail::query().exists().await.unwrap());
    assert_eq!(told("sale").await.get("receipt"), None);
    assert_eq!(sales_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f026_as5_1_a_changed_detail_is_found(app: Application) {
    kept(&app, receipt()).await.unwrap();
    for change in [
        "DROP TRIGGER receipt_details_no_update",
        "DROP TRIGGER receipt_details_no_delete",
        "UPDATE receipt_details SET account = '********4472'",
    ] {
        run(change).await.unwrap();
    }
    let found = sales_ledger::check().await.unwrap();
    assert!(
        matches!(found, Some(ChainStatus::Broken { .. })),
        "{found:?}"
    );
    run("DELETE FROM receipt_details").await.unwrap();
    let found = sales_ledger::check().await.unwrap();
    assert!(
        matches!(found, Some(ChainStatus::Broken { .. })),
        "{found:?}"
    );
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_as5_9_the_history_of_an_old_shop_stays_sound(app: Application) {
    old_shop::upgraded(&app).await;
    assert_eq!(sales_ledger::check().await.unwrap(), None);
    // A detail that no entry tells of.
    let sale = Sale::find_or_fail(old_shop::id("amount-differs"));
    let sale = sale.await.unwrap();
    let (id, shop) = (laravel::str::uuid7(), sale.shop_id);
    laravel::model::create!(ReceiptDetail {
        id: id,
        shop_id: shop,
        sale_id: sale.id,
        account_name: Some("L*** S.".to_owned()),
    })
    .await
    .unwrap();
    let found = sales_ledger::check().await.unwrap();
    assert!(
        matches!(found, Some(ChainStatus::Unrecorded { id: at, .. }) if at == id),
        "{found:?}"
    );
}
