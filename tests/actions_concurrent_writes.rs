//! Actions beside other writers: the recorder stores readings all the time, and two people can
//! save at once. A save waits its turn; it never fails because someone else wrote.

mod f003_common;

use std::time::Duration;

use app::actions::payment_methods::{self, MethodChanges};
use app::actions::sale_payments::NewPayment;
use app::actions::sales::{self, NewLine, NewSale, Place};
use app::actions::{Made, catalogue_items, shift_closings, shifts};
use app::http::resources::AppPaymentMethods;
use app::models::{
    AuditAction, AuditEntity, AuditEntry, ChainStatus, PaymentMethod, Plug, Reading, Sale, Shift,
};
use app::services::{AuditGate, receipt_photos, sales_ledger};
use app::support::{Money, now_ms};
use f003_common::*;
use laravel::db;
use laravel::storage;
use laravel::testing::prelude::*;
use tempfile::TempDir;

const ROUNDS: i64 = 150;

thread_local! {
    /// Deleted when the test's thread ends.
    static DIR: TempDir = TempDir::new().unwrap();
}

/// An app on its own database file. The usual test app keeps the whole test in one transaction
/// on one connection, where writers never meet.
fn on_its_own_file() -> Application {
    let file = DIR.with(|dir| dir.path().join("shop.db"));
    let url = format!(
        "sqlite://{}?mode=rwc&journal_mode=wal&synchronous=normal",
        file.display()
    );
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", url)
        .create()
}

async fn migrated_pos(app: &Application) -> Pos {
    app.command("migrate --force").await.assert_successful();
    pos().await
}

fn reading(plug: &Plug, ts_ms: i64) -> Reading {
    Reading {
        device_id: plug.id,
        ts_ms,
        shop_id: plug.shop_id,
        machine_id: None,
        power_w: 1.5,
        voltage_v: None,
        current_a: None,
        relay_on: true,
    }
}

/// Stores readings without a pause, as many plugs together do, until dropped.
async fn keep_recording(plug: &Plug) {
    for ts_ms in now_ms()..=i64::MAX {
        reading(plug, ts_ms).record().await.unwrap();
    }
}

async fn sell_detergent(p: &Pos, shift: &Shift, key: String) -> laravel::Result<Sale> {
    let line = NewLine {
        item_id: p.detergent.id,
        machine_id: None,
        quantity: 1,
        shown_minor: 1_500,
    };
    let sale = NewSale {
        submit_key: key,
        payment: NewPayment::Cash,
        lines: vec![line],
    };
    sales::record(&p.ana, Place::Shift(shift), sale, None, &Made::now()).await
}

/// Opens a shift, sells once and closes it, `ROUNDS` times.
async fn work_shifts(p: &Pos) {
    for round in 0..ROUNDS {
        let shift = shifts::open(&p.ana, p.shop.id, Money(0), None, &Made::now())
            .await
            .unwrap_or_else(|e| panic!("round {round}, open: {e:?}"));
        sell_detergent(p, &shift, format!("submit-key-{round:06}"))
            .await
            .unwrap_or_else(|e| panic!("round {round}, sale: {e:?}"));
        shift_closings::close(&p.ana, &shift, Money(1_500), None, &Made::now())
            .await
            .unwrap_or_else(|e| panic!("round {round}, close: {e:?}"));
    }
}

/// Changes one price `ROUNDS` times.
async fn change_prices(p: &Pos) {
    for round in 0..ROUNDS {
        let price = catalogue_items::ItemChanges {
            price: Some(Money(6_001 + round)),
            ..Default::default()
        };
        catalogue_items::update(p.owner.id, &p.wash, price, now_ms())
            .await
            .unwrap_or_else(|e| panic!("round {round}, price: {e:?}"));
    }
}

#[laravel::test(app = on_its_own_file)]
async fn saves_never_fail_beside_a_constant_writer(app: Application) {
    let p = migrated_pos(&app).await;
    let plug = Plug::factory().recycle(&p.shop).create().await.unwrap();
    tokio::select! {
        () = keep_recording(&plug) => unreachable!("the writer never ends"),
        () = work_shifts(&p) => {}
    }
    assert_eq!(count("sales").await, ROUNDS);
}

#[laravel::test(app = on_its_own_file)]
async fn the_audit_chain_stays_whole_when_actions_run_together(app: Application) {
    let p = migrated_pos(&app).await;
    let plug = Plug::factory().recycle(&p.shop).create().await.unwrap();
    tokio::select! {
        () = keep_recording(&plug) => unreachable!("the writer never ends"),
        _ = async { tokio::join!(work_shifts(&p), change_prices(&p)) } => {}
    }
    // Open, sale and close each round, and one price change.
    assert_eq!(
        AuditEntry::verify_chain().await.unwrap(),
        ChainStatus::Intact {
            entries: 4 * ROUNDS as u64
        }
    );
}

/// Gives the factory's prices and method the entries that adding them would have written.
async fn audit_factories(p: &Pos) {
    for item in [&p.wash, &p.dry, &p.detergent] {
        let price = item.current_price().await.unwrap().unwrap();
        let data = sales_ledger::price_data(&price);
        let (entity, action) = (AuditEntity::Item, AuditAction::Create);
        ledger::record(&p.owner, &p.shop, entity, item.id, action, data).await;
    }
    let data = sales_ledger::method_data(&p.gcash, None);
    let (entity, action) = (AuditEntity::PaymentMethod, AuditAction::Create);
    ledger::record(&p.owner, &p.shop, entity, p.gcash.method_id, action, data).await;
}

/// A check that read the entries before a sale and the rows after it would call the sale
/// unrecorded, and configuration changes would be refused.
#[laravel::test(app = on_its_own_file)]
async fn the_audit_check_raises_no_alarm_while_sales_are_saved(app: Application) {
    let p = migrated_pos(&app).await;
    audit_factories(&p).await;
    let gate = AuditGate::default();
    let keep_checking = async {
        loop {
            let status = gate.verify().await.unwrap();
            assert!(matches!(status, ChainStatus::Intact { .. }), "{status:?}");
        }
    };
    tokio::select! {
        () = keep_checking => unreachable!("the checks never end"),
        () = work_shifts(&p) => {}
    }
}

/// Retention deletes a day of readings in one transaction, which holds the write lock for a while.
#[laravel::test(app = on_its_own_file)]
async fn a_save_waits_for_a_long_write_to_end(app: Application) {
    let p = migrated_pos(&app).await;
    let plug = Plug::factory().recycle(&p.shop).create().await.unwrap();
    let shift = shifts::open(&p.ana, p.shop.id, Money(0), None, &Made::now())
        .await
        .unwrap();
    let (locked, lock_held) = tokio::sync::oneshot::channel();
    let long_write = db::transaction(async |_| {
        reading(&plug, now_ms()).record().await?;
        locked.send(()).unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        Ok(())
    });
    let close = async {
        lock_held.await.unwrap();
        shift_closings::close(&p.ana, &shift, Money(0), None, &Made::now()).await
    };
    let (written, closed) = tokio::join!(long_write, close);
    written.unwrap();
    assert!(!closed.unwrap().is_open());
}

/// The app asks for the methods again only when their number of changes is another one, so a list
/// with the number of a later change would keep its old names for good (015 research R7).
#[laravel::test(app = on_its_own_file)]
async fn f015_the_apps_methods_and_their_revision_are_of_one_moment(app: Application) {
    let p = migrated_pos(&app).await;
    let method = PaymentMethod::find_or_fail(p.gcash.method_id)
        .await
        .unwrap();
    let first = AppPaymentMethods::load(&p.shop).await.unwrap().revision;
    let rename = async {
        // A change adds a version and ends one, and the revision counts both.
        for change in 1..=ROUNDS {
            let changes = MethodChanges {
                name: Some((first + 2 * change).to_string()),
                ..Default::default()
            };
            payment_methods::update(p.owner.id, &method, changes, now_ms())
                .await
                .unwrap();
        }
    };
    let keep_reading = async {
        loop {
            let list = AppPaymentMethods::load(&p.shop).await.unwrap();
            if list.revision > first {
                assert_eq!(list.methods[0].name, list.revision.to_string());
            }
        }
    };
    tokio::select! {
        () = keep_reading => unreachable!("the app never stops asking"),
        () = rename => {}
    }
}

/// The app on screen and its background job may both deliver a photo.
#[laravel::test(app = on_its_own_file)]
async fn f015_a_photo_delivered_twice_at_once_is_stored_once(app: Application) {
    let _disk = storage::fake("receipts").unwrap();
    let p = migrated_pos(&app).await;
    let shift = shifts::open(&p.ana, p.shop.id, Money(0), None, &Made::now())
        .await
        .unwrap();
    let sale = sell_detergent(&p, &shift, "k".repeat(32)).await.unwrap();
    let keep = || receipt_photos::keep(&sale, "photo".into(), now_ms());
    let (one, other) = tokio::join!(keep(), keep());
    one.unwrap();
    other.unwrap();
    assert_eq!(count("receipt_photos").await, 1);
}
