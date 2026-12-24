//! 014 data-model.md: what the database itself refuses about orders, their numbers, steps and
//! names, and about payments made later.

mod f003_common;

use app::models::{CatalogueItem, Machine, MachineKind, Phone, PhoneSignIn, Shift, Shop, User};
use f003_common::ledger::{refused, run};
use f003_common::sql::{Values, accepted, insert, quoted};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

/// Two shops of one owner. The first has an open shift, a tablet, a washer and a dryer.
struct Rows {
    owner: User,
    shop: Shop,
    other: Shop,
    shift: Shift,
    phone: Phone,
    washer: Machine,
    dryer: Machine,
    item: CatalogueItem,
}

/// A sale and its order.
struct Sold {
    sale: Uuid,
    order: Uuid,
}

fn key() -> String {
    quoted(laravel::str::random(32))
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
    let phone = Phone::factory()
        .recycle(&shop)
        .recycle(&owner)
        .create()
        .await
        .unwrap();
    let machine = async |kind| {
        Machine::factory()
            .state(move |m, _| m.kind(kind))
            .recycle(&shop)
            .create()
            .await
            .unwrap()
    };
    Rows {
        washer: machine(MachineKind::Washer).await,
        dryer: machine(MachineKind::Dryer).await,
        item: CatalogueItem::factory()
            .recycle(&shop)
            .recycle(&owner)
            .create()
            .await
            .unwrap(),
        owner,
        shop,
        other,
        shift,
        phone,
    }
}

impl Rows {
    fn made(&self) -> Values {
        vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
        ]
    }

    fn sale(&self, id: Uuid, changes: &[(&str, &str)]) -> String {
        let mut row = self.made();
        row.extend([
            ("shift_id", quoted(self.shift.id)),
            ("recorded_by", quoted(self.owner.id)),
            ("total_minor", "6000".to_owned()),
            ("submit_key", key()),
            ("payment", "'later'".to_owned()),
        ]);
        row.retain(|(c, _)| *c != "id");
        row.push(("id", quoted(id)));
        insert("sales", &row, changes)
    }

    fn line(&self, sale: Uuid, kind: &str) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("line_no", "1".to_owned()),
            ("item_id", quoted(self.item.id)),
            ("item_name", "'Wash'".to_owned()),
            ("item_kind", quoted(kind)),
            ("quantity", "1".to_owned()),
            ("unit_price_minor", "6000".to_owned()),
            ("line_total_minor", "6000".to_owned()),
        ];
        insert("sale_lines", &row, &[])
    }

    fn number(&self, id: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("number", "48".to_owned()),
            ("given_ms", "5".to_owned()),
        ];
        insert("order_numbers", &row, changes)
    }

    fn order(&self, sale: Uuid, number: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("number_id", quoted(number)),
            ("number", "48".to_owned()),
        ];
        insert("orders", &row, changes)
    }

    /// A sale of `kind` with no order.
    async fn sold(&self, kind: &str, changes: &[(&str, &str)]) -> Uuid {
        let sale = uuid7();
        accepted(&self.sale(sale, changes)).await;
        accepted(&self.line(sale, kind)).await;
        sale
    }

    /// A wash to be paid later, with its order.
    async fn wash(&self) -> Sold {
        let sale = self.sold("washer", &[]).await;
        let (number, order) = (uuid7(), uuid7());
        accepted(&self.number(number, &[])).await;
        accepted(&self.order(sale, number, &[("id", &quoted(order))])).await;
        Sold { sale, order }
    }

    /// The first wash of `order` put in the washer.
    fn entry(&self, order: Uuid, changes: &[(&str, &str)]) -> String {
        let mut row = self.made();
        row.extend([
            ("order_id", quoted(order)),
            ("step", "'put_in'".to_owned()),
            ("run_kind", "'washer'".to_owned()),
            ("run_no", "1".to_owned()),
            ("machine_id", quoted(self.washer.id)),
            ("user_id", quoted(self.owner.id)),
            ("submit_key", key()),
            ("position", "1".to_owned()),
        ]);
        insert("queue_entries", &row, changes)
    }

    fn payment(&self, sale: Uuid, changes: &[(&str, &str)]) -> String {
        let mut row = self.made();
        row.extend([
            ("sale_id", quoted(sale)),
            ("shift_id", quoted(self.shift.id)),
            ("payment", "'cash'".to_owned()),
            ("amount_minor", "6000".to_owned()),
            ("user_id", quoted(self.owner.id)),
            ("submit_key", key()),
        ]);
        insert("later_payments", &row, changes)
    }

    fn undo(&self, payment: Uuid, changes: &[(&str, &str)]) -> String {
        let mut row = self.made();
        row.extend([
            ("payment_id", quoted(payment)),
            ("reason", "'wrong order'".to_owned()),
            ("requested_by", quoted(self.owner.id)),
        ]);
        insert("payment_undo_requests", &row, changes)
    }

    fn decision(&self, table: &str, request: Uuid, outcome: &str, ts_ms: i64) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("request_id", quoted(request)),
            ("outcome", quoted(outcome)),
            ("decided_by", quoted(self.owner.id)),
            ("ts_ms", ts_ms.to_string()),
        ];
        insert(table, &row, &[])
    }

    /// The tablet's record under `submit_key`, stored or held.
    fn record(&self, id: Uuid, submit_key: &str, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("phone_id", quoted(self.phone.id)),
            ("record_key", submit_key.to_owned()),
            ("seq", "1".to_owned()),
            ("kind", "'payment'".to_owned()),
            ("made_ms", "5".to_owned()),
            ("arrived_ms", "9".to_owned()),
            ("payload", "'{}'".to_owned()),
            ("outcome", "'held'".to_owned()),
            ("held_reason", "'unreadable'".to_owned()),
        ];
        insert("phone_records", &row, changes)
    }
}

/// `step` of the first wash with no machine.
fn of_run(step: &'static str) -> [(&'static str, &'static str); 2] {
    [("step", step), ("machine_id", "NULL")]
}

/// `step` of the whole order.
fn of_order(step: &'static str) -> Vec<(&'static str, &'static str)> {
    [
        &of_run(step)[..],
        &[("run_kind", "NULL"), ("run_no", "NULL")],
    ]
    .concat()
}

fn with<'a>(base: &[(&'a str, &'a str)], more: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    base.iter().chain(more).copied().collect()
}

#[laravel::test]
async fn f014_schema_a_number_is_given_once_and_belongs_to_its_tablet(_app: Application) {
    let r = rows().await;
    for number in ["1", "9999"] {
        accepted(&r.number(uuid7(), &[("number", number)])).await;
    }
    for wrong in ["0", "10000", "NULL"] {
        refused(&r.number(uuid7(), &[("number", wrong)])).await;
    }
    refused(&r.number(uuid7(), &[("shop_id", &quoted(uuid7()))])).await;
    let phone = quoted(r.phone.id);
    let other = quoted(r.other.id);
    refused(&r.number(uuid7(), &[("phone_id", &phone), ("shop_id", &other)])).await;
    refused("UPDATE order_numbers SET number = 2").await;
    refused("DELETE FROM order_numbers").await;

    let (web, tablet) = (uuid7(), uuid7());
    accepted(&r.number(web, &[])).await;
    accepted(&r.number(tablet, &[("phone_id", &phone)])).await;
    let sale = r.sold("washer", &[]).await;
    refused(&r.order(sale, tablet, &[])).await;
    refused(&r.order(sale, web, &[("number", "49")])).await;
    refused(&r.order(sale, uuid7(), &[])).await;
    accepted(&r.order(sale, web, &[])).await;
    let second = r.sold("washer", &[]).await;
    refused(&r.order(second, web, &[])).await;
    let of_tablet = r.sold("dryer", &[("phone_id", &phone)]).await;
    accepted(&r.order(of_tablet, tablet, &[])).await;
}

#[laravel::test]
async fn f014_schema_a_sale_of_a_wash_or_a_dry_has_one_order(_app: Application) {
    let r = rows().await;
    let sold = r.wash().await;
    let number = uuid7();
    accepted(&r.number(number, &[])).await;
    refused(&r.order(sold.sale, number, &[])).await;
    let other = quoted(r.other.id);
    let sale = r.sold("washer", &[]).await;
    refused(&r.order(sale, number, &[("shop_id", &other)])).await;
    let product = r.sold("product", &[]).await;
    refused(&r.order(product, number, &[])).await;
    refused("UPDATE orders SET number = 49").await;
    refused("DELETE FROM orders").await;
}

#[laravel::test]
async fn f014_schema_a_step_says_what_it_needs_and_no_more(_app: Application) {
    let r = rows().await;
    let order = r.wash().await.order;
    let (washer, dryer) = (quoted(r.washer.id), quoted(r.dryer.id));
    let entry = |changes: &[(&str, &str)]| r.entry(order, changes);

    accepted(&entry(&[])).await;
    accepted(&entry(&[("step", "'move'")])).await;
    accepted(&entry(&[("run_kind", "'dryer'"), ("machine_id", &dryer)])).await;
    refused(&entry(&[("machine_id", &dryer)])).await;
    refused(&entry(&[("machine_id", "NULL")])).await;
    refused(&entry(&[("step", "'move'"), ("machine_id", "NULL")])).await;
    refused(&entry(&[("run_no", "0")])).await;
    refused(&entry(&[("run_no", "NULL")])).await;
    refused(&entry(&[("run_kind", "NULL")])).await;
    refused(&entry(&[("run_kind", "'counted'")])).await;
    refused(&entry(&[("step", "'wash'")])).await;

    for step in ["'take_out'", "'still_in'"] {
        accepted(&entry(&of_run(step))).await;
        refused(&entry(&with(&of_run(step), &[("machine_id", &washer)]))).await;
        refused(&entry(&with(&of_run(step), &[("reason", "'x'")]))).await;
        refused(&entry(&of_order(step))).await;
    }
    refused(&entry(&of_run("'not_done'"))).await;
    refused(&entry(&with(&of_run("'not_done'"), &[("reason", "'  '")]))).await;
    let long = quoted("x".repeat(201));
    refused(&entry(&with(&of_run("'not_done'"), &[("reason", &long)]))).await;
    accepted(&entry(&with(
        &of_run("'not_done'"),
        &[("reason", "'torn'")],
    )))
    .await;

    for step in ["'packed'", "'named'", "'released'"] {
        accepted(&entry(&of_order(step))).await;
        refused(&entry(&of_run(step))).await;
    }
    accepted(&entry(&with(
        &of_order("'released'"),
        &[("reason", "'early'")],
    )))
    .await;
    refused(&entry(&with(&of_order("'packed'"), &[("reason", "'x'")]))).await;
}

#[laravel::test]
async fn f014_schema_an_undo_names_a_step_of_its_own_order(_app: Application) {
    let r = rows().await;
    let (order, other) = (r.wash().await.order, r.wash().await.order);
    let (step, undo, name) = (uuid7(), uuid7(), uuid7());
    let id = |id: Uuid| quoted(id);
    accepted(&r.entry(order, &[("id", &id(step))])).await;
    let named = of_order("'named'");
    accepted(&r.entry(order, &with(&named, &[("id", &id(name))]))).await;

    let plain = of_order("'undo'");
    refused(&r.entry(order, &plain)).await;
    let (of_step, of_name, of_undo) = (id(step), id(name), id(undo));
    refused(&r.entry(other, &with(&plain, &[("undoes_id", &of_step)]))).await;
    refused(&r.entry(order, &with(&plain, &[("undoes_id", &of_name)]))).await;
    refused(&r.entry(order, &[("undoes_id", &of_step)])).await;
    accepted(&r.entry(
        order,
        &with(
            &plain,
            &[("undoes_id", &of_step), ("id", &of_undo), ("reason", "'x'")],
        ),
    ))
    .await;
    refused(&r.entry(order, &with(&plain, &[("undoes_id", &of_undo)]))).await;
}

#[laravel::test]
async fn f014_schema_a_step_is_stored_once_and_stays(_app: Application) {
    let r = rows().await;
    let order = r.wash().await.order;
    let same = key();
    accepted(&r.entry(order, &[("submit_key", &same)])).await;
    refused(&r.entry(order, &[("submit_key", &same)])).await;
    accepted(&r.entry(order, &[("submit_key", &same), ("position", "2")])).await;
    refused(&r.entry(order, &[("position", "0")])).await;
    refused(&r.entry(order, &[("submit_key", "'short'")])).await;
    refused(&r.entry(order, &[("arrived_ms", "4")])).await;
    refused(&r.entry(order, &[("user_id", &quoted(uuid7()))])).await;
    refused(&r.entry(order, &[("shop_id", &quoted(r.other.id))])).await;
    refused("UPDATE queue_entries SET run_no = 2").await;
    refused("DELETE FROM queue_entries").await;
}

#[laravel::test]
async fn f014_schema_only_names_are_changed_and_deleted(_app: Application) {
    let r = rows().await;
    let order = r.wash().await.order;
    let name = |changes: &[(&str, &str)]| {
        let row = vec![
            ("order_id", quoted(order)),
            ("shop_id", quoted(r.shop.id)),
            ("name", "'Maria'".to_owned()),
            ("ts_ms", "5".to_owned()),
        ];
        insert("order_names", &row, changes)
    };
    for wrong in ["''", "' Maria'", "'Maria '", &quoted("x".repeat(41))] {
        refused(&name(&[("name", wrong)])).await;
    }
    refused(&name(&[("shop_id", &quoted(r.other.id))])).await;
    accepted(&name(&[("name", &quoted("x".repeat(40)))])).await;
    refused(&name(&[])).await;
    accepted("UPDATE order_names SET name = 'Ben', ts_ms = 6").await;
    let second = r.wash().await.order;
    refused(&format!("UPDATE order_names SET order_id = '{second}'")).await;
    assert_eq!(run("DELETE FROM order_names").await, Ok(1));
}

#[laravel::test]
async fn f014_schema_only_a_held_record_keeps_a_name(_app: Application) {
    let r = rows().await;
    let (held, stored) = (uuid7(), uuid7());
    accepted(&r.record(held, &key(), &[])).await;
    let sign_in = PhoneSignIn::factory()
        .recycle(&r.phone)
        .recycle(&r.shop)
        .recycle(&r.owner)
        .create()
        .await
        .unwrap();
    let (user, sign_in) = (quoted(r.owner.id), quoted(sign_in.id));
    let as_stored = [
        ("outcome", "'stored'"),
        ("held_reason", "NULL"),
        ("user_id", &user),
        ("sign_in_id", &sign_in),
    ];
    accepted(&r.record(stored, &key(), &as_stored)).await;
    let name = |record: Uuid, name: &str| {
        let row = vec![
            ("record_id", quoted(record)),
            ("shop_id", quoted(r.shop.id)),
            ("name", quoted(name)),
        ];
        insert("held_names", &row, &[])
    };
    refused(&name(stored, "Maria")).await;
    refused(&name(held, " Maria")).await;
    accepted(&name(held, "Maria")).await;
    refused("UPDATE held_names SET name = 'Ben'").await;
    assert_eq!(run("DELETE FROM held_names").await, Ok(1));

    for kind in ["'queue'", "'payment'", "'payment_undo'"] {
        accepted(&r.record(uuid7(), &key(), &[("kind", kind)])).await;
    }
    refused(&r.record(uuid7(), &key(), &[("kind", "'order'")])).await;
    let not_paid = with(
        &as_stored,
        &[("outcome", "'held'"), ("held_reason", "'not_paid'")],
    );
    let not_paid: Vec<_> = not_paid[2..].to_vec();
    accepted(&r.record(uuid7(), &key(), &not_paid)).await;
}

#[laravel::test]
async fn f014_schema_a_payment_is_the_whole_total_of_a_sale_paid_later(_app: Application) {
    let r = rows().await;
    let sale = r.wash().await.sale;
    let cash = r.sold("washer", &[("payment", "'cash'")]).await;
    refused(&r.payment(cash, &[])).await;
    for wrong in ["0", "5999", "6001"] {
        refused(&r.payment(sale, &[("amount_minor", wrong)])).await;
    }
    refused(&r.payment(sale, &[("payment", "'later'")])).await;
    refused(&r.payment(sale, &[("payment", "'method'")])).await;
    refused(&r.payment(sale, &[("payment_ref", "'A'"), ("ref_source", "'typed'")])).await;
    refused(&r.payment(sale, &[("arrived_ms", "4")])).await;
    refused(&r.payment(sale, &[("shop_id", &quoted(r.other.id))])).await;
    let same = key();
    accepted(&r.payment(sale, &[("submit_key", &same)])).await;
    refused(&r.payment(sale, &[("submit_key", &same)])).await;
    // two tablets each took a payment: both are kept (AS8-11)
    accepted(&r.payment(sale, &[])).await;
    refused("UPDATE later_payments SET amount_minor = 1").await;
    refused("DELETE FROM later_payments").await;
}

#[laravel::test]
async fn f014_schema_a_payment_belongs_to_an_open_shift(_app: Application) {
    let r = rows().await;
    let sale = r.wash().await.sale;
    let phone = quoted(r.phone.id);
    refused(&r.payment(sale, &[("shift_id", "NULL")])).await;
    let closed = "UPDATE shifts SET closed_by = opened_by, closed_ms = opened_ms, \
                  closed_arrived_ms = opened_arrived_ms, closed_certain = 1, counted_minor = 0, \
                  expected_minor = 0";
    accepted(closed).await;
    refused(&r.payment(sale, &[])).await;
    accepted(&r.payment(sale, &[("shift_id", "NULL")])).await;
    refused(&r.payment(sale, &[("shift_id", "NULL"), ("phone_id", &phone)])).await;

    let late = key();
    let of_tablet = [("submit_key", late.as_str()), ("phone_id", phone.as_str())];
    refused(&r.payment(sale, &of_tablet)).await;
    accepted(&r.record(uuid7(), &late, &[])).await;
    accepted(&r.payment(sale, &of_tablet)).await;
}

#[laravel::test]
async fn f014_schema_a_voided_sale_owes_nothing(_app: Application) {
    let r = rows().await;
    let sale = r.wash().await.sale;
    let request = uuid7();
    let mut row = r.made();
    row.extend([
        ("sale_id", quoted(sale)),
        ("reason", "'left'".to_owned()),
        ("requested_by", quoted(r.owner.id)),
    ]);
    accepted(&insert("void_requests", &row, &[("id", &quoted(request))])).await;
    accepted(&r.payment(sale, &[])).await;
    accepted(&r.decision("void_decisions", request, "approve", 20)).await;
    refused(&r.payment(sale, &[])).await;

    let phone = quoted(r.phone.id);
    let of_tablet = |made: &'static str| [("ts_ms", made), ("arrived_ms", "30")];
    let from = [("phone_id", phone.as_str())];
    accepted(&r.payment(sale, &with(&from, &of_tablet("19")))).await;
    refused(&r.payment(sale, &with(&from, &of_tablet("20")))).await;
}

#[laravel::test]
async fn f014_schema_an_undo_of_a_payment_works_as_a_void(_app: Application) {
    let r = rows().await;
    let sale = r.wash().await.sale;
    let payment = uuid7();
    accepted(&r.payment(sale, &[("id", &quoted(payment))])).await;
    refused(&r.undo(uuid7(), &[])).await;
    refused(&r.undo(payment, &[("shop_id", &quoted(r.other.id))])).await;
    refused(&r.undo(payment, &[("reason", "'  '")])).await;
    refused(&r.undo(payment, &[("reason", &quoted("x".repeat(201)))])).await;

    let (first, second) = (uuid7(), uuid7());
    accepted(&r.undo(payment, &[("id", &quoted(first))])).await;
    refused(&r.undo(payment, &[])).await;
    let table = "payment_undo_decisions";
    refused(&r.decision(table, first, "accept", 9)).await;
    accepted(&r.decision(table, first, "reject", 9)).await;
    refused(&r.decision(table, first, "approve", 9)).await;
    accepted(&r.undo(payment, &[("id", &quoted(second))])).await;
    accepted(&r.decision(table, second, "approve", 9)).await;
    refused(&r.undo(payment, &[])).await;
    for table in ["payment_undo_requests", "payment_undo_decisions"] {
        refused(&format!("UPDATE {table} SET ts_ms = 1")).await;
        refused(&format!("DELETE FROM {table}")).await;
    }
}

#[laravel::test]
async fn f014_schema_a_later_payment_has_its_own_photo(_app: Application) {
    let r = rows().await;
    let sold = r.wash().await;
    let other = r.wash().await.sale;
    let payment = uuid7();
    accepted(&r.payment(sold.sale, &[("id", &quoted(payment))])).await;
    let photo = |sale: Uuid, payment: &str| {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(r.shop.id)),
            ("sale_id", quoted(sale)),
            ("payment_id", payment.to_owned()),
            ("path", "'a.jpg'".to_owned()),
            ("bytes", "10".to_owned()),
            ("arrived_ms", "5".to_owned()),
        ];
        insert("receipt_photos", &row, &[])
    };
    let of_payment = quoted(payment);
    refused(&photo(other, &of_payment)).await;
    accepted(&photo(sold.sale, &of_payment)).await;
    refused(&photo(sold.sale, &of_payment)).await;
    accepted(&photo(sold.sale, "NULL")).await;
    refused(&photo(sold.sale, "NULL")).await;
}

#[laravel::test]
async fn f014_schema_a_sale_has_no_machine(_app: Application) {
    rows().await;
    let columns = run("SELECT machine_id FROM sale_lines").await;
    assert!(columns.is_err(), "a sale line still has a machine");
}
