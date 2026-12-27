//! 018 data-model.md: what the database itself refuses about packages, their parts and the parts
//! of a sale.

use crate::f003_common;

use app::models::{CatalogueItem, ItemKind, Phone, PhoneSignIn, Shop, User};
use f003_common::ledger::refused;
use f003_common::sql::{Values, accepted, insert, quoted};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

/// Two shops of one owner. The first has a package, a wash, a dry and two products.
struct Rows {
    owner: User,
    shop: Shop,
    other: Shop,
    package: Uuid,
    wash: CatalogueItem,
    fold: CatalogueItem,
    ariel: CatalogueItem,
    tide: CatalogueItem,
    elsewhere: CatalogueItem,
}

fn catalogue_item(id: Uuid, shop: &Shop, changes: &[(&str, &str)]) -> String {
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("name", quoted(id)),
        ("kind", "'package'".to_owned()),
        ("icon", "'package'".to_owned()),
        ("colour", "0".to_owned()),
        ("created_ms", "5".to_owned()),
    ];
    insert("catalogue_items", &row, changes)
}

async fn rows() -> Rows {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let other = Shop::factory().create().await.unwrap();
    let item = async |of: &Shop, kind| {
        CatalogueItem::factory()
            .of(kind)
            .recycle(of)
            .create()
            .await
            .unwrap()
    };
    let package = uuid7();
    accepted(&catalogue_item(package, &shop, &[])).await;
    Rows {
        package,
        wash: item(&shop, ItemKind::Washer).await,
        fold: item(&shop, ItemKind::Service).await,
        ariel: item(&shop, ItemKind::Product).await,
        tide: item(&shop, ItemKind::Product).await,
        elsewhere: item(&other, ItemKind::Service).await,
        owner,
        shop,
        other,
    }
}

impl Rows {
    fn part(&self, id: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("package_id", quoted(self.package)),
            ("from_ms", "5".to_owned()),
            ("part_no", "1".to_owned()),
            ("quantity", "1".to_owned()),
            ("set_by", quoted(self.owner.id)),
        ];
        insert("package_parts", &row, changes)
    }

    fn part_item(&self, part: Uuid, item: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("part_id", quoted(part)),
            ("item_id", quoted(item)),
            ("usual", "0".to_owned()),
        ];
        insert("package_part_items", &row, changes)
    }

    /// The id of the only line, of `item` and `kind`, of a new sale.
    async fn line(&self, item: Uuid, kind: &str) -> (Uuid, Uuid) {
        let (sale, line) = (uuid7(), uuid7());
        let row: Values = vec![
            ("id", quoted(sale)),
            ("shop_id", quoted(self.shop.id)),
            ("recorded_by", quoted(self.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
            ("payment", "'cash'".to_owned()),
            ("total_minor", "17000".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
        ];
        accepted(&insert("sales", &row, &[])).await;
        let row = vec![
            ("id", quoted(line)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("line_no", "1".to_owned()),
            ("item_id", quoted(item)),
            ("item_name", "'Standard'".to_owned()),
            ("item_kind", quoted(kind)),
            ("quantity", "1".to_owned()),
            ("unit_price_minor", "17000".to_owned()),
            ("line_total_minor", "17000".to_owned()),
        ];
        accepted(&insert("sale_lines", &row, &[])).await;
        (sale, line)
    }

    fn sold_part(&self, id: Uuid, line: Uuid, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_line_id", quoted(line)),
            ("part_no", "1".to_owned()),
            ("item_id", quoted(self.wash.id)),
            ("item_name", "'Wash'".to_owned()),
            ("item_kind", "'washer'".to_owned()),
            ("quantity", "1".to_owned()),
            ("unit_price_minor", "7000".to_owned()),
        ];
        insert("sale_line_parts", &row, changes)
    }

    fn stock(&self, changes: &[(&str, &str)]) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("item_id", quoted(self.ariel.id)),
            ("type", "'sold'".to_owned()),
            ("delta", "-1".to_owned()),
            ("recorded_by", quoted(self.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
        ];
        insert("stock_entries", &row, changes)
    }

    async fn order(&self, sale: Uuid) -> String {
        let number = uuid7();
        let row = vec![
            ("id", quoted(number)),
            ("shop_id", quoted(self.shop.id)),
            ("number", "48".to_owned()),
            ("given_ms", "5".to_owned()),
        ];
        accepted(&insert("order_numbers", &row, &[])).await;
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("number_id", quoted(number)),
            ("number", "48".to_owned()),
        ];
        insert("orders", &row, &[])
    }
}

async fn cannot_be_changed_or_emptied(table: &str) {
    refused(&format!("UPDATE {table} SET shop_id = shop_id")).await;
    refused(&format!("DELETE FROM {table}")).await;
}

#[laravel::test]
async fn f018_schema_a_package_has_its_own_picture_and_nothing_of_a_product(_app: Application) {
    let r = rows().await;
    let item = |changes: &[(&str, &str)]| catalogue_item(uuid7(), &r.shop, changes);
    accepted(&item(&[("colour", "12")])).await;
    refused(&item(&[("icon", "'shirt'")])).await;
    refused(&item(&[("icon", "NULL")])).await;
    refused(&item(&[("colour", "NULL")])).await;
    refused(&item(&[("unit", "'pack'")])).await;
    refused(&item(&[("low_stock", "1")])).await;
    refused(&item(&[("kind", "'bundle'")])).await;
}

#[laravel::test]
async fn f018_schema_a_part_is_of_a_package_of_its_shop(_app: Application) {
    let r = rows().await;
    accepted(&r.part(uuid7(), &[])).await;
    refused(&r.part(uuid7(), &[])).await;
    accepted(&r.part(uuid7(), &[("from_ms", "6")])).await;

    let part = |changes: &[(&str, &str)]| {
        let mut changes = changes.to_vec();
        changes.push(("part_no", "2"));
        r.part(uuid7(), &changes)
    };
    let wash = quoted(r.wash.id);
    let other = quoted(r.other.id);
    refused(&part(&[("package_id", &wash)])).await;
    refused(&part(&[("shop_id", &other)])).await;
    refused(&r.part(uuid7(), &[("part_no", "0")])).await;
    for wrong in ["0", "100", "NULL"] {
        refused(&part(&[("quantity", wrong)])).await;
    }
    let long = quoted("x".repeat(41));
    for wrong in ["''", "'  '", &long] {
        refused(&part(&[("name", wrong)])).await;
    }
    let longest = quoted("x".repeat(40));
    accepted(&part(&[("name", &longest), ("quantity", "99")])).await;
    cannot_be_changed_or_emptied("package_parts").await;
}

#[laravel::test]
async fn f018_schema_a_part_has_each_item_once_and_one_usual(_app: Application) {
    let r = rows().await;
    let part = uuid7();
    accepted(&r.part(part, &[("name", "'Detergent'")])).await;
    accepted(&r.part_item(part, r.ariel.id, &[("usual", "1")])).await;
    refused(&r.part_item(part, r.ariel.id, &[])).await;
    refused(&r.part_item(part, r.tide.id, &[("usual", "1")])).await;
    refused(&r.part_item(part, r.tide.id, &[("usual", "2")])).await;
    accepted(&r.part_item(part, r.tide.id, &[])).await;

    refused(&r.part_item(part, r.package, &[])).await;
    refused(&r.part_item(part, r.elsewhere.id, &[])).await;
    refused(&r.part_item(uuid7(), r.fold.id, &[])).await;
    let other = quoted(r.other.id);
    refused(&r.part_item(part, r.elsewhere.id, &[("shop_id", &other)])).await;
    cannot_be_changed_or_emptied("package_part_items").await;
}

#[laravel::test]
async fn f018_schema_only_a_line_of_a_package_has_parts(_app: Application) {
    let r = rows().await;
    let (_, line) = r.line(r.package, "package").await;
    accepted(&r.sold_part(uuid7(), line, &[])).await;
    refused(&r.sold_part(uuid7(), line, &[])).await;

    let part = |changes: &[(&str, &str)]| {
        let mut changes = changes.to_vec();
        changes.push(("part_no", "2"));
        r.sold_part(uuid7(), line, &changes)
    };
    refused(&part(&[("item_kind", "'package'")])).await;
    refused(&part(&[("quantity", "0")])).await;
    refused(&part(&[("unit_price_minor", "0")])).await;
    refused(&part(&[("choice_name", "''")])).await;
    refused(&r.sold_part(uuid7(), line, &[("part_no", "0")])).await;
    let (other, elsewhere) = (quoted(r.other.id), quoted(r.elsewhere.id));
    refused(&part(&[("item_id", &elsewhere)])).await;
    refused(&part(&[("item_id", &elsewhere), ("shop_id", &other)])).await;
    accepted(&part(&[("choice_name", "'Detergent'")])).await;

    let (_, washed) = r.line(r.wash.id, "washer").await;
    refused(&r.sold_part(uuid7(), washed, &[])).await;
    cannot_be_changed_or_emptied("sale_line_parts").await;
}

#[laravel::test]
async fn f018_schema_units_leave_once_for_each_part_of_a_sale(_app: Application) {
    let r = rows().await;
    let (sale, line) = r.line(r.package, "package").await;
    let part = uuid7();
    let ariel = quoted(r.ariel.id);
    let of_ariel = [("item_id", &*ariel), ("item_kind", "'product'")];
    accepted(&r.sold_part(part, line, &of_ariel)).await;

    let (sale, part, unknown) = (quoted(sale), quoted(part), quoted(uuid7()));
    let sold = |part| r.stock(&[("sale_id", &sale), ("sale_part_id", part)]);
    refused(&sold(&unknown)).await;
    refused(&r.stock(&[
        ("type", "'stock_in'"),
        ("delta", "1"),
        ("sale_part_id", &part),
    ]))
    .await;
    accepted(&sold(&part)).await;
    refused(&sold(&part)).await;
    accepted(&sold("NULL")).await;
    accepted(&sold("NULL")).await;
}

#[laravel::test]
async fn f018_schema_a_package_with_a_wash_in_it_makes_an_order(_app: Application) {
    let r = rows().await;
    let (sale, line) = r.line(r.package, "package").await;
    let fold = quoted(r.fold.id);
    let folding = [("item_id", &*fold), ("item_kind", "'service'")];
    accepted(&r.sold_part(uuid7(), line, &folding)).await;
    refused(&r.order(sale).await).await;
    accepted(&r.sold_part(uuid7(), line, &[("part_no", "2")])).await;
    accepted(&r.order(sale).await).await;
}

#[laravel::test]
async fn f018_schema_the_history_and_the_held_records_know_the_new_words(_app: Application) {
    let r = rows().await;
    let last = "COALESCE((SELECT hash FROM audit_log ORDER BY rowid DESC LIMIT 1), zeroblob(32))"
        .to_owned();
    let entry = vec![
        ("id", quoted(uuid7())),
        ("ts_ms", "5".to_owned()),
        ("shop_id", quoted(r.shop.id)),
        ("entity", "'item'".to_owned()),
        ("entity_id", quoted(r.package)),
        ("action", "'set_parts'".to_owned()),
        ("data", "'{}'".to_owned()),
        ("prev_hash", last),
        ("hash", "randomblob(32)".to_owned()),
    ];
    accepted(&insert("audit_log", &entry, &[])).await;

    let phone = Phone::factory()
        .recycle(&r.shop)
        .recycle(&r.owner)
        .create()
        .await
        .unwrap();
    let sign_in = PhoneSignIn::factory()
        .recycle(&phone)
        .recycle(&r.shop)
        .recycle(&r.owner)
        .create()
        .await
        .unwrap();
    let held = vec![
        ("id", quoted(uuid7())),
        ("shop_id", quoted(r.shop.id)),
        ("phone_id", quoted(phone.id)),
        ("record_key", quoted(laravel::str::random(32))),
        ("seq", "1".to_owned()),
        ("kind", "'sale'".to_owned()),
        ("user_id", quoted(r.owner.id)),
        ("sign_in_id", quoted(sign_in.id)),
        ("made_ms", "5".to_owned()),
        ("arrived_ms", "9".to_owned()),
        ("payload", "'{}'".to_owned()),
        ("outcome", "'held'".to_owned()),
        ("held_reason", "'unknown_parts'".to_owned()),
    ];
    accepted(&insert("phone_records", &held, &[])).await;
}
