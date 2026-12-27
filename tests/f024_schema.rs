//! 024 data-model.md "New tables" and "Changed tables": what the database itself refuses about the
//! ways an item is sold, its add-ons, what was taken, additions to an order and payments of several
//! sales.

use crate::f003_common;

use app::models::{CatalogueItem, ItemKind, Shop, User};
use f003_common::ledger::refused;
use f003_common::sql::{Values, accepted, insert, quoted};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

/// Two shops of one owner. The first has a wash, two services and a product.
struct Rows {
    owner: User,
    shop: Shop,
    other: Shop,
    wash: Uuid,
    deep: Uuid,
    sole: Uuid,
    laces: Uuid,
    package: Uuid,
    elsewhere: Uuid,
}

/// A sale of one line, and that line.
#[derive(Clone, Copy)]
struct Sold {
    sale: Uuid,
    line: Uuid,
}

async fn rows() -> Rows {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let other = Shop::factory().create().await.unwrap();
    let item = async |of: &Shop, kind| {
        let item = CatalogueItem::factory().of(kind).recycle(of).create().await;
        item.unwrap().id
    };
    Rows {
        wash: item(&shop, ItemKind::Washer).await,
        deep: item(&shop, ItemKind::Service).await,
        sole: item(&shop, ItemKind::Service).await,
        laces: item(&shop, ItemKind::Product).await,
        package: item(&shop, ItemKind::Package).await,
        elsewhere: item(&other, ItemKind::Service).await,
        owner,
        shop,
        other,
    }
}

impl Rows {
    fn way(&self, item: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("item_id", quoted(item)),
            ("from_ms", "5".to_owned()),
            ("sold", "'alone'".to_owned()),
            ("one_only", "0".to_owned()),
            ("set_by", quoted(self.owner.id)),
        ];
        insert("item_ways", &row, changes)
    }

    fn set(&self, id: Uuid, item: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("item_id", quoted(item)),
            ("from_ms", "5".to_owned()),
            ("set_by", quoted(self.owner.id)),
        ];
        insert("add_on_sets", &row, changes)
    }

    fn offered(&self, set: Uuid, place: i64, item: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("set_id", quoted(set)),
            ("shop_id", quoted(self.shop.id)),
            ("place", place.to_string()),
            ("add_on_id", quoted(item)),
        ];
        insert("add_on_set_items", &row, changes)
    }

    async fn sale(&self, payment: &str, total: i64) -> Uuid {
        let sale = uuid7();
        let row: Values = vec![
            ("id", quoted(sale)),
            ("shop_id", quoted(self.shop.id)),
            ("recorded_by", quoted(self.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
            ("payment", quoted(payment)),
            ("total_minor", total.to_string()),
            ("submit_key", quoted(laravel::str::random(32))),
        ];
        accepted(&insert("sales", &row, &[])).await;
        sale
    }

    /// Two of `item` at 50 each, to be paid later.
    async fn sold(&self, item: Uuid, kind: &str, tracked: bool) -> Sold {
        let (sale, line) = (self.sale("later", 10_000).await, uuid7());
        let row = vec![
            ("id", quoted(line)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("line_no", "1".to_owned()),
            ("item_id", quoted(item)),
            ("item_name", "'Deep Cleaning'".to_owned()),
            ("item_kind", quoted(kind)),
            ("quantity", "2".to_owned()),
            ("unit_price_minor", "5000".to_owned()),
            ("line_total_minor", "10000".to_owned()),
            ("tracked", i64::from(tracked).to_string()),
        ];
        accepted(&insert("sale_lines", &row, &[])).await;
        Sold { sale, line }
    }

    fn taken(&self, id: Uuid, with: Sold, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(with.sale)),
            ("sale_line_id", quoted(with.line)),
            ("piece", "1".to_owned()),
            ("place", "1".to_owned()),
            ("item_id", quoted(self.sole)),
            ("item_name", "'Sole Unyellowing'".to_owned()),
            ("item_kind", "'service'".to_owned()),
            ("quantity", "1".to_owned()),
            ("unit_price_minor", "15000".to_owned()),
        ];
        insert("sale_add_ons", &row, changes)
    }

    async fn order(&self, sale: Uuid, number: i64) -> (Uuid, String) {
        let (order, number_id) = (uuid7(), uuid7());
        let row = vec![
            ("id", quoted(number_id)),
            ("shop_id", quoted(self.shop.id)),
            ("number", number.to_string()),
            ("given_ms", "5".to_owned()),
        ];
        accepted(&insert("order_numbers", &row, &[])).await;
        let row = vec![
            ("id", quoted(order)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("number_id", quoted(number_id)),
            ("number", number.to_string()),
        ];
        (order, insert("orders", &row, &[]))
    }

    /// An order of a wash, and the extra sale of 150 that is to be added to it.
    async fn order_and_extra(&self) -> (Sold, Uuid, Uuid) {
        let first = self.sold(self.wash, "washer", false).await;
        let (order, sql) = self.order(first.sale, 48).await;
        accepted(&sql).await;
        (first, order, self.sale("later", 15_000).await)
    }

    fn adds(&self, sale: Uuid, order: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("sale_id", quoted(sale)),
            ("shop_id", quoted(self.shop.id)),
            ("order_id", quoted(order)),
        ];
        insert("order_additions", &row, changes)
    }

    fn step(&self, order: Uuid) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("order_id", quoted(order)),
            ("step", "'started'".to_owned()),
            ("position", "1".to_owned()),
            ("user_id", quoted(self.owner.id)),
            ("ts_ms", "6".to_owned()),
            ("arrived_ms", "6".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
        ];
        insert("queue_entries", &row, &[])
    }

    fn stock(&self, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("item_id", quoted(self.laces)),
            ("type", "'sold'".to_owned()),
            ("delta", "-1".to_owned()),
            ("recorded_by", quoted(self.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
        ];
        insert("stock_entries", &row, changes)
    }

    fn payment(&self, id: Uuid, sale: Uuid, amount: i64, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("payment", "'cash'".to_owned()),
            ("amount_minor", amount.to_string()),
            ("user_id", quoted(self.owner.id)),
            ("ts_ms", "7".to_owned()),
            ("arrived_ms", "7".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
        ];
        insert("later_payments", &row, changes)
    }

    fn undo(&self, payment: Uuid) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("payment_id", quoted(payment)),
            ("reason", "'Wrong order'".to_owned()),
            ("requested_by", quoted(self.owner.id)),
            ("ts_ms", "8".to_owned()),
            ("arrived_ms", "8".to_owned()),
        ];
        insert("payment_undo_requests", &row, &[])
    }
}

async fn cannot_be_changed_or_emptied(table: &str) {
    refused(&format!("UPDATE {table} SET shop_id = shop_id")).await;
    refused(&format!("DELETE FROM {table}")).await;
}

#[laravel::test]
async fn f024_schema_only_a_product_or_a_service_has_a_way(_app: Application) {
    let r = rows().await;
    accepted(&r.way(r.sole, &[("sold", "'add_on'"), ("one_only", "1")])).await;
    accepted(&r.way(r.laces, &[("sold", "'choice'")])).await;
    refused(&r.way(r.wash, &[])).await;
    refused(&r.way(r.package, &[])).await;
    refused(&r.way(r.sole, &[("sold", "'never'")])).await;
    refused(&r.way(r.sole, &[("one_only", "2")])).await;
    refused(&r.way(r.elsewhere, &[])).await;
    refused(&r.way(r.sole, &[("shop_id", &quoted(r.other.id))])).await;
    cannot_be_changed_or_emptied("item_ways").await;
}

#[laravel::test]
async fn f024_schema_a_set_offers_each_item_once_and_may_be_empty(_app: Application) {
    let r = rows().await;
    let set = uuid7();
    accepted(&r.set(set, r.deep, &[])).await;
    accepted(&r.set(uuid7(), r.wash, &[])).await;
    accepted(&r.set(uuid7(), r.package, &[])).await;
    refused(&r.set(uuid7(), r.laces, &[])).await;
    refused(&r.set(uuid7(), r.elsewhere, &[])).await;

    accepted(&r.offered(set, 1, r.sole, &[])).await;
    refused(&r.offered(set, 1, r.laces, &[])).await;
    refused(&r.offered(set, 2, r.sole, &[])).await;
    refused(&r.offered(set, 0, r.laces, &[])).await;
    accepted(&r.offered(set, 2, r.laces, &[])).await;
    refused(&r.offered(set, 3, r.wash, &[])).await;
    refused(&r.offered(set, 3, r.package, &[])).await;
    refused(&r.offered(set, 3, r.elsewhere, &[])).await;
    refused(&r.offered(set, 3, r.elsewhere, &[("shop_id", &quoted(r.other.id))])).await;
    refused(&r.offered(uuid7(), 1, r.sole, &[])).await;
    cannot_be_changed_or_emptied("add_on_set_items").await;
    cannot_be_changed_or_emptied("add_on_sets").await;
}

#[laravel::test]
async fn f024_schema_an_add_on_is_taken_with_a_single_item_of_its_sale(_app: Application) {
    let r = rows().await;
    let sold = r.sold(r.deep, "service", true).await;
    let elsewhere = r.sold(r.deep, "service", true).await;
    accepted(&r.taken(uuid7(), sold, &[])).await;
    refused(&r.taken(uuid7(), sold, &[])).await;
    accepted(&r.taken(uuid7(), sold, &[("piece", "2")])).await;

    let laces = quoted(r.laces);
    let taken = |changes: &[(&str, &str)]| {
        let mut all = vec![("item_id", &*laces), ("item_kind", "'product'")];
        all.extend(changes);
        r.taken(uuid7(), sold, &all)
    };
    for wrong in [
        ("piece", "0"),
        ("piece", "3"),
        ("place", "0"),
        ("quantity", "0"),
        ("quantity", "100"),
        ("unit_price_minor", "0"),
        ("item_name", "''"),
        ("item_kind", "'washer'"),
        ("tracked", "1"),
        ("asks_photo", "'optional'"),
        ("no_photo", "'camera'"),
        ("sale_line_id", &quoted(elsewhere.line)),
        ("item_id", &quoted(r.elsewhere)),
        ("shop_id", &quoted(r.other.id)),
    ] {
        refused(&taken(&[wrong])).await;
    }
    accepted(&taken(&[("quantity", "99")])).await;
    cannot_be_changed_or_emptied("sale_add_ons").await;
}

#[laravel::test]
async fn f024_schema_a_photo_is_missing_only_where_the_add_on_requires_one(_app: Application) {
    let r = rows().await;
    let sold = r.sold(r.deep, "service", true).await;
    let service = |piece, asks, no_photo| {
        let changes = [
            ("piece", piece),
            ("asks_photo", asks),
            ("no_photo", no_photo),
        ];
        r.taken(uuid7(), sold, &changes)
    };
    refused(&service("1", "'optional'", "'camera'")).await;
    refused(&service("1", "'required'", "'lost'")).await;
    refused(&service("1", "'always'", "NULL")).await;
    accepted(&service("1", "'required'", "'camera'")).await;
    accepted(&service("2", "'optional'", "NULL")).await;
}

#[laravel::test]
async fn f024_schema_an_extra_sale_takes_with_the_first_sale_of_its_order(_app: Application) {
    let r = rows().await;
    let (first, order, extra) = r.order_and_extra().await;
    let with_first = Sold {
        sale: extra,
        line: first.line,
    };
    refused(&r.taken(uuid7(), with_first, &[])).await;

    refused(&r.adds(first.sale, order, &[])).await;
    refused(&r.adds(extra, uuid7(), &[])).await;
    refused(&r.adds(extra, order, &[("reason", "'late'")])).await;
    refused(&r.adds(extra, order, &[("shop_id", &quoted(r.other.id))])).await;
    accepted(&r.adds(extra, order, &[("reason", "'repeated'")])).await;
    refused(&r.adds(extra, order, &[])).await;

    refused(&r.taken(uuid7(), with_first, &[("asks_photo", "'optional'")])).await;
    refused(&r.taken(uuid7(), with_first, &[("piece", "3")])).await;
    let stranger = r.sold(r.wash, "washer", false).await;
    let with_stranger = Sold {
        sale: extra,
        line: stranger.line,
    };
    refused(&r.taken(uuid7(), with_stranger, &[])).await;
    accepted(&r.taken(uuid7(), with_first, &[("piece", "2")])).await;

    let (_, second) = r.order(extra, 49).await;
    refused(&second).await;
    cannot_be_changed_or_emptied("order_additions").await;
}

#[laravel::test]
async fn f024_schema_a_tracked_add_on_makes_an_order_and_has_steps(_app: Application) {
    let r = rows().await;
    let sold = r.sold(r.deep, "service", false).await;
    accepted(&r.taken(uuid7(), sold, &[])).await;
    let (_, sql) = r.order(sold.sale, 50).await;
    refused(&sql).await;
    let tracked = [("piece", "2"), ("tracked", "1")];
    accepted(&r.taken(uuid7(), sold, &tracked)).await;
    let (order, sql) = r.order(sold.sale, 51).await;
    accepted(&sql).await;
    accepted(&r.step(order)).await;

    let (first, order, extra) = r.order_and_extra().await;
    refused(&r.step(order)).await;
    accepted(&r.adds(extra, order, &[])).await;
    let with_first = Sold {
        sale: extra,
        line: first.line,
    };
    accepted(&r.taken(uuid7(), with_first, &[("tracked", "1")])).await;
    accepted(&r.step(order)).await;
}

#[laravel::test]
async fn f024_schema_units_leave_once_for_each_add_on(_app: Application) {
    let r = rows().await;
    let sold = r.sold(r.deep, "service", true).await;
    let other = r.sold(r.deep, "service", true).await;
    let (laces, sole) = (uuid7(), uuid7());
    let of_laces = [("item_id", &*quoted(r.laces)), ("item_kind", "'product'")];
    accepted(&r.taken(laces, sold, &of_laces)).await;
    accepted(&r.taken(sole, sold, &[])).await;

    let (sale, other, laces) = (quoted(sold.sale), quoted(other.sale), quoted(laces));
    let (sole, unknown) = (quoted(sole), quoted(uuid7()));
    let left = |sale, add_on| r.stock(&[("sale_id", sale), ("sale_add_on_id", add_on)]);
    refused(&left(&sale, &unknown)).await;
    refused(&left(&sale, &sole)).await;
    refused(&left(&other, &laces)).await;
    let came = [
        ("type", "'stock_in'"),
        ("delta", "1"),
        ("sale_add_on_id", &*laces),
    ];
    refused(&r.stock(&came)).await;
    accepted(&left(&sale, &laces)).await;
    refused(&left(&sale, &laces)).await;
    accepted(&left(&sale, "NULL")).await;
    accepted(&left(&sale, "NULL")).await;
}

#[laravel::test]
async fn f024_schema_a_payment_of_several_sales_is_one_payment(_app: Application) {
    let r = rows().await;
    let (first, order, extra) = r.order_and_extra().await;
    accepted(&r.adds(extra, order, &[])).await;
    let third = r.sold(r.wash, "washer", false).await.sale;
    let (paid, second) = (uuid7(), uuid7());
    accepted(&r.payment(paid, first.sale, 10_000, &[])).await;

    let (with, itself) = (quoted(paid), quoted(second));
    let row = |changes: &[(&str, &str)]| {
        let mut all = vec![("with_id", &*with)];
        all.extend(changes);
        r.payment(second, extra, 15_000, &all)
    };
    let someone = quoted(User::factory().create().await.unwrap().id);
    refused(&row(&[("ts_ms", "6")])).await;
    refused(&row(&[("user_id", &someone)])).await;
    refused(&row(&[("with_id", &quoted(uuid7()))])).await;
    refused(&row(&[("with_id", &itself)])).await;
    refused(&row(&[
        ("payment_ref", "'5550001112223'"),
        ("ref_source", "'typed'"),
    ]))
    .await;
    accepted(&row(&[])).await;
    refused(&r.payment(uuid7(), third, 10_000, &[("with_id", &itself)])).await;

    refused(&r.undo(second)).await;
    accepted(&r.undo(paid)).await;
}
