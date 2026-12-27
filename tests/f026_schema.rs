//! 026 data-model.md: what the database itself refuses about receipt details and received ticks.

use crate::f026_common;

use app::models::Order;
use f026_common::f014::f003::ledger::refused;
use f026_common::f014::f003::sql::{Values, accepted, insert, quoted};
use f026_common::f014::{Floor, floor};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

struct Rows {
    shop: Uuid,
    owner: Uuid,
    /// Paid by GCash with a photo.
    photographed: Uuid,
    /// The same, without one.
    typed: Uuid,
    cash: Uuid,
    /// Paid later by GCash with a photo.
    order: Order,
    later: Uuid,
}

async fn sale(floor: &Floor<'_>, reference: &str, changes: &[(&str, &str)]) -> Uuid {
    let id = uuid7();
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(floor.p.shop.id)),
        ("recorded_by", quoted(floor.p.owner.id)),
        ("ts_ms", "1".to_owned()),
        ("arrived_ms", "1".to_owned()),
        ("total_minor", "100".to_owned()),
        ("submit_key", quoted(laravel::str::random(32))),
        ("payment", "'method'".to_owned()),
        ("payment_version_id", quoted(floor.p.gcash.id)),
        ("payment_ref", quoted(reference)),
        ("ref_source", "'typed'".to_owned()),
    ];
    accepted(&insert("sales", &row, changes)).await;
    id
}

async fn rows(app: &Application) -> Rows {
    let floor = floor(app).await;
    let hash = quoted("a".repeat(64));
    let photo = [("photo_sha256", hash.as_str())];
    let photographed = sale(&floor, "REF001", &photo).await;
    let typed = sale(&floor, "REF002", &[]).await;
    let cash = floor.sell(1, 0, None).await.sale_id;
    let order = floor.sell_later(None, 1, 0).await;
    let owed = floor.sale(&order).await.total_minor;
    let later = uuid7();
    let row = vec![
        ("id", quoted(later)),
        ("sale_id", quoted(order.sale_id)),
        ("shop_id", quoted(floor.p.shop.id)),
        ("user_id", quoted(floor.p.owner.id)),
        ("ts_ms", "2".to_owned()),
        ("arrived_ms", "2".to_owned()),
        ("amount_minor", owed.to_string()),
        ("submit_key", quoted(laravel::str::random(32))),
        ("payment", "'method'".to_owned()),
        ("payment_version_id", quoted(floor.p.gcash.id)),
        ("payment_ref", "'REF003'".to_owned()),
        ("ref_source", "'typed'".to_owned()),
        ("photo_sha256", hash.clone()),
    ];
    accepted(&insert("later_payments", &row, &[])).await;
    Rows {
        shop: floor.p.shop.id,
        owner: floor.p.owner.id,
        photographed,
        typed,
        cash,
        order,
        later,
    }
}

impl Rows {
    fn detail(&self, sale: Uuid, changes: &[(&str, &str)]) -> String {
        let row: Values = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop)),
            ("sale_id", quoted(sale)),
            ("account", "'09*****0142'".to_owned()),
        ];
        insert("receipt_details", &row, changes)
    }

    fn tick(&self, sale: Uuid, changes: &[(&str, &str)]) -> String {
        let row: Values = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop)),
            ("sale_id", quoted(sale)),
            ("received", "1".to_owned()),
            ("user_id", quoted(self.owner)),
            ("ts_ms", "3".to_owned()),
        ];
        insert("received_entries", &row, changes)
    }
}

#[laravel::test]
async fn f026_schema_details_are_of_one_payment_with_a_photo(app: Application) {
    let r = rows(&app).await;
    for sale in [r.typed, r.cash, r.order.sale_id] {
        refused(&r.detail(sale, &[])).await;
    }
    let later = quoted(r.later);
    refused(&r.detail(r.photographed, &[("payment_id", &later)])).await;
    accepted(&r.detail(r.photographed, &[])).await;
    refused(&r.detail(r.photographed, &[])).await;
    accepted(&r.detail(r.order.sale_id, &[("payment_id", &later)])).await;
    refused(&r.detail(r.order.sale_id, &[("payment_id", &later)])).await;
    refused("UPDATE receipt_details SET account = 'x'").await;
    refused("DELETE FROM receipt_details").await;
}

#[laravel::test]
async fn f026_schema_a_detail_out_of_bounds_is_refused(app: Application) {
    let r = rows(&app).await;
    let (long, longer) = (quoted("x".repeat(65)), quoted("x".repeat(101)));
    let wrong: [&[(&str, &str)]; 14] = [
        &[("account", "NULL")],
        &[("account", "''")],
        &[("account", &long)],
        &[("account_name", &longer)],
        &[("reference", &long)],
        &[("instapay", "'123456'")],
        &[("instapay_key", "'123456'")],
        &[("instapay", "'1234567'"), ("instapay_key", "'1234567'")],
        &[("read_day", "'5 Dec 2026'")],
        &[("read_time", "'09:30'")],
        &[("fee_minor", "-1")],
        &[("state", "'done'")],
        &[("account_fits", "2")],
        &[("date_fits", "2")],
    ];
    for changes in wrong {
        refused(&r.detail(r.photographed, changes)).await;
    }
    let all = [
        ("reference", "'IPX 1'"),
        ("instapay", "'000123'"),
        ("instapay_key", "'000123'"),
        ("read_day", "'2026-12-05'"),
        ("read_time", "'09:30'"),
        ("account_name", "'MA** S.'"),
        ("fee_minor", "1500"),
        ("state", "'complete'"),
        ("account_fits", "1"),
        ("date_fits", "0"),
    ];
    accepted(&r.detail(r.photographed, &all)).await;
}

#[laravel::test]
async fn f026_schema_a_tick_is_of_a_payment_by_a_method_and_stays(app: Application) {
    let r = rows(&app).await;
    for sale in [r.cash, r.order.sale_id] {
        refused(&r.tick(sale, &[])).await;
    }
    refused(&r.tick(r.typed, &[("received", "2")])).await;
    refused(&r.tick(r.typed, &[("user_id", "NULL")])).await;
    accepted(&r.tick(r.typed, &[])).await;
    accepted(&r.tick(r.typed, &[("received", "0")])).await;
    let later = quoted(r.later);
    accepted(&r.tick(r.order.sale_id, &[("payment_id", &later)])).await;
    refused("UPDATE received_entries SET received = 1").await;
    refused("DELETE FROM received_entries").await;
}
