//! 015 FR-002 and constitution II: methods, their codes, how a sale was paid and the totals of a
//! closing are checked against the history like every other money row.

use crate::f003_common;

use app::actions::payment_methods::{self, MethodChanges};
use app::models::{
    AuditAction, AuditEntity, ChainStatus, PaymentCode, PaymentMethod, PaymentMethodVersion, Sale,
    ShiftMethodTotal, Shop,
};
use app::services::{AuditGate, sales_ledger};
use f003_common::ledger::{self, Kit, run};
use f003_common::{last_entry, method_of};
use laravel::model::{create, update};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;
use std::time::Duration;

/// The ledger's shop with the method BPI, its code and a sale paid by it, each with its entry.
struct Paid {
    kit: Kit,
    shop: Shop,
    bpi: PaymentMethodVersion,
    code: PaymentCode,
    sale: Sale,
}

async fn paid() -> Paid {
    let kit = ledger::kit().await;
    let shop = Shop::find_or_fail(kit.shift.shop_id).await.unwrap();
    let method = PaymentMethod::factory()
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    let code = PaymentCode::factory()
        .recycle(&shop)
        .recycle(&method)
        .recycle(&kit.owner)
        .create()
        .await
        .unwrap();
    let bpi = PaymentMethodVersion::factory()
        .recycle(&shop)
        .recycle(&method)
        .recycle(&kit.owner)
        .named("BPI")
        .code(&code)
        .create()
        .await
        .unwrap();
    let data = sales_ledger::method_data(&bpi, Some(&code));
    let (owner, method) = (&kit.owner, AuditEntity::PaymentMethod);
    ledger::record(
        owner,
        &shop,
        method,
        bpi.method_id,
        AuditAction::Create,
        data,
    )
    .await;
    let sale = Sale::factory()
        .recycle(&shop)
        .recycle(&kit.shift)
        .recycle(owner)
        .paid_by(&bpi, "BPI0001")
        .create()
        .await
        .unwrap();
    let data = sales_ledger::sale_data(&sale, &[], &[], &[], &[]);
    ledger::record(
        owner,
        &shop,
        AuditEntity::Sale,
        sale.id,
        AuditAction::Record,
        data,
    )
    .await;
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
    Paid {
        kit,
        shop,
        bpi,
        code,
        sale,
    }
}

async fn verdict() -> ChainStatus {
    AuditGate::new(true).verify().await.unwrap()
}

/// The history no longer agrees with the row that the newest entry of `id` records.
async fn assert_broken(id: Uuid) {
    let first_bad_id = last_entry(id).await.id;
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}

#[laravel::test]
async fn f015_a_method_changed_past_the_app_is_found(_app: Application) {
    let p = paid().await;
    run("DROP TRIGGER payment_method_versions_end_only")
        .await
        .unwrap();
    run("UPDATE payment_method_versions SET name = 'Mine'")
        .await
        .unwrap();
    assert_broken(p.bpi.method_id).await;
}

/// The number is all a customer has to pay by, so this too sends money to another account.
#[laravel::test]
async fn f015_a_number_changed_past_the_app_is_found(_app: Application) {
    let p = paid().await;
    let (shop, owner) = (&p.shop, &p.kit.owner);
    let card = method_of(shop, owner, "Card", |v| v).await;
    let data = sales_ledger::method_data(&card, None);
    let (entity, action) = (AuditEntity::PaymentMethod, AuditAction::Create);
    ledger::record(owner, shop, entity, card.method_id, action, data).await;
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));

    run("DROP TRIGGER payment_method_versions_end_only")
        .await
        .unwrap();
    run("UPDATE payment_method_versions SET number = '0917 555 0124' WHERE name = 'Card'")
        .await
        .unwrap();
    assert_broken(card.method_id).await;
}

/// The worst change there is: money sent to another account.
#[laravel::test]
async fn f015_a_code_changed_past_the_app_is_found(_app: Application) {
    let p = paid().await;
    run("DROP TRIGGER payment_codes_no_update").await.unwrap();
    run("UPDATE payment_codes SET content = 'another account'")
        .await
        .unwrap();
    assert_broken(p.bpi.method_id).await;
}

#[laravel::test]
async fn f015_a_method_the_history_does_not_know_is_found(_app: Application) {
    let p = paid().await;
    let secret = method_of(&p.shop, &p.kit.owner, "Mine", |v| v).await;
    assert_eq!(
        verdict().await,
        ChainStatus::Unrecorded {
            entity: "payment_method_versions",
            id: secret.id
        }
    );
}

/// A second method, with its entry and no sale.
async fn spare(p: &Paid) -> PaymentMethodVersion {
    let spare = method_of(&p.shop, &p.kit.owner, "Card", |v| v).await;
    entered(p, &spare, AuditAction::Create).await;
    spare
}

async fn entered(p: &Paid, version: &PaymentMethodVersion, action: AuditAction) {
    let data = sales_ledger::method_data(version, None);
    let (owner, entity) = (&p.kit.owner, AuditEntity::PaymentMethod);
    ledger::record(owner, &p.shop, entity, version.method_id, action, data).await;
}

#[laravel::test]
async fn f015_a_method_deleted_in_the_app_agrees_with_the_history(_app: Application) {
    let p = paid().await;
    let spare = spare(&p).await;
    let method = PaymentMethod::find_or_fail(spare.method_id).await.unwrap();
    payment_methods::delete(p.kit.owner.id, &method, spare.from_ms)
        .await
        .unwrap();
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
}

/// A version that began with the one before it could be taken for the older of the two, and so for the
/// last one of a deleted method.
#[laravel::test]
async fn f015_a_change_after_the_clock_was_set_back_comes_after_the_old_version(_app: Application) {
    let p = paid().await;
    let spare = spare(&p).await;
    let method = PaymentMethod::find_or_fail(spare.method_id).await.unwrap();
    let renamed = MethodChanges {
        name: Some("Debit card".to_owned()),
        ..MethodChanges::default()
    };
    let changed = payment_methods::update(p.kit.owner.id, &method, renamed, spare.from_ms - 60_000)
        .await
        .unwrap();
    assert!(changed.from_ms > spare.from_ms);
    assert_eq!(method.last().await.unwrap().id, changed.id);
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
}

/// Nobody can take a method out of every list without a trace.
#[laravel::test]
async fn f015_a_method_deleted_past_the_app_is_found(_app: Application) {
    let p = paid().await;
    let spare = spare(&p).await;
    run("UPDATE payment_method_versions SET superseded_ms = from_ms WHERE name = 'Card'")
        .await
        .unwrap();
    assert_eq!(
        verdict().await,
        ChainStatus::Unrecorded {
            entity: "payment_method_versions",
            id: spare.id
        }
    );
}

#[laravel::test]
async fn f015_a_deletion_that_did_not_happen_is_found(_app: Application) {
    let p = paid().await;
    let spare = spare(&p).await;
    // Entries of one millisecond have no order.
    tokio::time::sleep(Duration::from_millis(2)).await;
    entered(&p, &spare, AuditAction::Delete).await;
    assert_broken(spare.method_id).await;
}

#[laravel::test]
async fn f015_a_code_no_method_uses_is_found(_app: Application) {
    let p = paid().await;
    let method = PaymentMethod::find_or_fail(p.bpi.method_id).await.unwrap();
    let spare = PaymentCode::factory()
        .recycle(&p.shop)
        .recycle(&method)
        .recycle(&p.kit.owner)
        .create()
        .await
        .unwrap();
    assert_ne!(spare.id, p.code.id);
    assert_eq!(
        verdict().await,
        ChainStatus::Unrecorded {
            entity: "payment_codes",
            id: spare.id
        }
    );
}

#[laravel::test]
async fn f015_a_changed_reference_or_method_of_a_sale_is_found(_app: Application) {
    let p = paid().await;
    run("DROP TRIGGER sales_no_update").await.unwrap();
    run("UPDATE sales SET payment_ref = 'BPI0009' WHERE payment = 'method'")
        .await
        .unwrap();
    assert_broken(p.sale.id).await;
}

/// The kit's shift closed with BPI's total stored, both in the history.
async fn closed(p: &Paid) -> ShiftMethodTotal {
    let now = app::support::now_ms();
    update!(app::models::Shift::query().filter(app::models::Shift::id.eq(p.kit.shift.id)) {
        closed_by: Some(p.kit.owner.id),
        closed_ms: Some(now),
        closed_arrived_ms: Some(now),
        closed_certain: Some(true),
        counted_minor: Some(0),
        expected_minor: Some(0),
    })
    .await
    .unwrap();
    let total = create!(ShiftMethodTotal {
        shop_id: p.shop.id,
        shift_id: p.kit.shift.id,
        method_id: p.bpi.method_id,
        name: "BPI",
        total_minor: 100,
    })
    .await
    .unwrap();
    let shift = app::models::Shift::find_or_fail(p.kit.shift.id)
        .await
        .unwrap();
    let data = sales_ledger::shift_close_data(&shift, std::slice::from_ref(&total));
    let (owner, entity) = (&p.kit.owner, AuditEntity::Shift);
    ledger::record(owner, &p.shop, entity, shift.id, AuditAction::Close, data).await;
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
    total
}

#[laravel::test]
async fn f015_a_changed_method_total_of_a_closing_is_found(_app: Application) {
    let p = paid().await;
    closed(&p).await;
    run("DROP TRIGGER shift_method_totals_no_update")
        .await
        .unwrap();
    run("UPDATE shift_method_totals SET total_minor = 90")
        .await
        .unwrap();
    assert_broken(p.kit.shift.id).await;
}

#[laravel::test]
async fn f015_a_method_total_the_closing_did_not_have_is_found(_app: Application) {
    let p = paid().await;
    let total = closed(&p).await;
    let other = PaymentMethod::factory()
        .recycle(&p.shop)
        .create()
        .await
        .unwrap();
    let id = uuid7();
    run(&format!(
        "INSERT INTO shift_method_totals (id, shop_id, shift_id, method_id, name, total_minor)
         VALUES ('{id}', '{}', '{}', '{}', 'Mine', 100)",
        total.shop_id, total.shift_id, other.id
    ))
    .await
    .unwrap();
    assert_eq!(
        verdict().await,
        ChainStatus::Unrecorded {
            entity: "shift_method_totals",
            id
        }
    );
}
