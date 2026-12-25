//! 021 data-model.md: what the database itself refuses about what an item asks for, the names of
//! sales, the steps of services and the photos taken for them.

mod f003_common;

use app::models::{CatalogueItem, Shop, User};
use f003_common::ledger::{refused, run};
use f003_common::sql::{accepted, insert, quoted};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

type Changes<'a> = &'a [(&'a str, &'a str)];

const TRACKED: Changes = &[("tracked", "1")];

/// Two shops of one owner.
struct Rows {
    owner: User,
    shop: Shop,
    other: Shop,
    item: CatalogueItem,
}

/// A sale with one line.
#[derive(Clone, Copy)]
struct Sold {
    sale: Uuid,
    line: Uuid,
}

async fn rows() -> Rows {
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory().create().await.unwrap();
    let other = Shop::factory().create().await.unwrap();
    let item = CatalogueItem::factory().recycle(&shop).create();
    Rows {
        item: item.await.unwrap(),
        owner,
        shop,
        other,
    }
}

impl Rows {
    fn item(&self, kind: &str, changes: Changes) -> String {
        let id = uuid7();
        let mut row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("name", quoted(id)),
            ("kind", quoted(kind)),
            ("created_ms", "5".to_owned()),
        ];
        if !matches!(kind, "washer" | "dryer") {
            let icon = if kind == "package" { kind } else { "stars" };
            row.extend([("icon", quoted(icon)), ("colour", "0".to_owned())]);
        }
        if kind == "product" {
            row.push(("unit", "'piece'".to_owned()));
        }
        insert("catalogue_items", &row, changes)
    }

    /// A sale at 5 with no lines.
    async fn sale(&self) -> Uuid {
        let sale = uuid7();
        let row = vec![
            ("id", quoted(sale)),
            ("shop_id", quoted(self.shop.id)),
            ("recorded_by", quoted(self.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
            ("payment", "'cash'".to_owned()),
            ("total_minor", "6000".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
        ];
        accepted(&insert("sales", &row, &[])).await;
        sale
    }

    fn line(&self, sold: Sold, kind: &str, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(sold.line)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sold.sale)),
            ("line_no", "1".to_owned()),
            ("item_id", quoted(self.item.id)),
            ("item_name", "'Item'".to_owned()),
            ("item_kind", quoted(kind)),
            ("quantity", "1".to_owned()),
            ("unit_price_minor", "6000".to_owned()),
            ("line_total_minor", "6000".to_owned()),
        ];
        insert("sale_lines", &row, changes)
    }

    fn part(&self, id: Uuid, line: Uuid, kind: &str, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_line_id", quoted(line)),
            ("part_no", "1".to_owned()),
            ("item_id", quoted(self.item.id)),
            ("item_name", "'Item'".to_owned()),
            ("item_kind", quoted(kind)),
            ("quantity", "1".to_owned()),
            ("unit_price_minor", "6000".to_owned()),
        ];
        insert("sale_line_parts", &row, changes)
    }

    async fn sold(&self, kind: &str, changes: Changes<'_>) -> Sold {
        let sale = self.sale().await;
        let line = uuid7();
        let sold = Sold { sale, line };
        accepted(&self.line(sold, kind, changes)).await;
        sold
    }

    /// A package with one part of `kind`.
    async fn packed(&self, kind: &str, changes: Changes<'_>) -> (Sold, Uuid) {
        let sold = self.sold("package", &[]).await;
        let part = uuid7();
        accepted(&self.part(part, sold.line, kind, changes)).await;
        (sold, part)
    }

    /// The order of `sale`, with a number of its own.
    async fn order(&self, id: Uuid, sale: Uuid) -> String {
        let number = uuid7();
        let row = vec![
            ("id", quoted(number)),
            ("shop_id", quoted(self.shop.id)),
            ("number", "48".to_owned()),
            ("given_ms", "5".to_owned()),
        ];
        accepted(&insert("order_numbers", &row, &[])).await;
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sale)),
            ("number_id", quoted(number)),
            ("number", "48".to_owned()),
        ];
        insert("orders", &row, &[])
    }

    async fn ordered(&self, sale: Uuid) -> Uuid {
        let order = uuid7();
        accepted(&self.order(order, sale).await).await;
        order
    }

    fn step(&self, order: Uuid, step: &str, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("order_id", quoted(order)),
            ("step", quoted(step)),
            ("user_id", quoted(self.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
            ("position", "1".to_owned()),
        ];
        insert("queue_entries", &row, changes)
    }

    fn name(&self, sale: Uuid, changes: Changes) -> String {
        let row = vec![
            ("sale_id", quoted(sale)),
            ("shop_id", quoted(self.shop.id)),
            ("name", "'Maria'".to_owned()),
            ("ts_ms", "5".to_owned()),
        ];
        insert("sale_names", &row, changes)
    }

    /// The first photo of `sold`, whose fingerprint is all `letter`.
    fn photo(&self, sold: Sold, letter: &str, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            ("shop_id", quoted(self.shop.id)),
            ("sale_id", quoted(sold.sale)),
            ("sale_line_id", quoted(sold.line)),
            ("position", "1".to_owned()),
            ("sha256", quoted(letter.repeat(64))),
            ("taken_ms", "4".to_owned()),
        ];
        insert("service_photos", &row, changes)
    }

    fn file(&self, photo: Uuid, changes: Changes) -> String {
        let row = vec![
            ("photo_id", quoted(photo)),
            ("shop_id", quoted(self.shop.id)),
            ("bytes", "300000".to_owned()),
            ("small_bytes", "20000".to_owned()),
            ("arrived_ms", "9".to_owned()),
        ];
        insert("service_photo_files", &row, changes)
    }
}

#[laravel::test]
async fn f021_schema_only_a_wash_a_dry_and_a_service_ask_and_only_a_service_is_tracked(
    _app: Application,
) {
    let r = rows().await;
    for kind in ["washer", "dryer", "service", "product", "package"] {
        accepted(&r.item(kind, &[])).await;
    }
    for column in ["asks_photo", "asks_name"] {
        for kind in ["washer", "dryer", "service"] {
            for asks in ["'no'", "'optional'", "'required'"] {
                accepted(&r.item(kind, &[(column, asks)])).await;
            }
            for wrong in ["'yes'", "''", "NULL"] {
                refused(&r.item(kind, &[(column, wrong)])).await;
            }
        }
        for kind in ["product", "package"] {
            for asks in ["'optional'", "'required'"] {
                refused(&r.item(kind, &[(column, asks)])).await;
            }
        }
    }
    accepted(&r.item("service", TRACKED)).await;
    for kind in ["washer", "dryer", "product", "package"] {
        refused(&r.item(kind, TRACKED)).await;
    }
    for wrong in ["2", "NULL"] {
        refused(&r.item("service", &[("tracked", wrong)])).await;
    }
}

#[laravel::test]
async fn f021_schema_a_sold_line_and_a_part_say_if_they_are_tracked_and_why_a_photo_is_missing(
    _app: Application,
) {
    let r = rows().await;
    let package = r.sold("package", &[]).await.line;
    let kinds = ["washer", "dryer", "service", "product"];
    for (at, kind) in kinds.into_iter().enumerate() {
        let at = (at + 1).to_string();
        let asks = kind != "product";
        let cases: [(&str, &str, bool); 7] = [
            ("tracked", "1", kind == "service"),
            ("tracked", "2", false),
            ("no_photo", "'camera'", asks),
            ("no_photo", "'space'", asks),
            ("no_photo", "'skipped'", asks),
            ("no_photo", "'forgot'", false),
            ("no_photo", "''", false),
        ];
        for (case, (column, value, taken)) in cases.into_iter().enumerate() {
            let sold = Sold {
                sale: r.sale().await,
                line: uuid7(),
            };
            let line = r.line(sold, kind, &[(column, value)]);
            let part_no = format!("{at}{case}");
            let changes = [(column, value), ("part_no", &part_no)];
            let part = r.part(uuid7(), package, kind, &changes);
            for sql in [line, part] {
                if taken {
                    accepted(&sql).await;
                } else {
                    refused(&sql).await;
                }
            }
        }
    }
    for change in [("tracked", "1"), ("no_photo", "'camera'")] {
        let sold = Sold {
            sale: r.sale().await,
            line: uuid7(),
        };
        refused(&r.line(sold, "package", &[change])).await;
    }
    refused("UPDATE sale_lines SET tracked = 0").await;
    refused("UPDATE sale_line_parts SET no_photo = NULL").await;
}

#[laravel::test]
async fn f021_schema_a_sale_with_something_to_do_makes_an_order(_app: Application) {
    let r = rows().await;
    for (kind, changes, makes) in [
        ("washer", &[][..], true),
        ("dryer", &[], true),
        ("service", TRACKED, true),
        ("service", &[], false),
        ("product", &[], false),
    ] {
        let alone = r.sold(kind, changes).await;
        let (packed, _) = r.packed(kind, changes).await;
        for sold in [alone, packed] {
            let order = r.order(uuid7(), sold.sale).await;
            if makes {
                accepted(&order).await;
            } else {
                refused(&order).await;
            }
        }
    }
}

#[laravel::test]
async fn f021_schema_only_an_order_with_a_tracked_service_is_started_and_finished(
    _app: Application,
) {
    let r = rows().await;
    let alone = r.sold("service", TRACKED).await;
    let (packed, _) = r.packed("service", TRACKED).await;
    for sold in [alone, packed] {
        let order = r.ordered(sold.sale).await;
        for step in ["started", "finished"] {
            accepted(&r.step(order, step, &[])).await;
            refused(&r.step(order, step, &[("reason", "'x'")])).await;
            refused(&r.step(order, step, &[("run_kind", "'washer'"), ("run_no", "1")])).await;
        }
    }
    let wash = r.sold("washer", &[]).await;
    let wash = r.ordered(wash.sale).await;
    for step in ["started", "finished"] {
        refused(&r.step(wash, step, &[])).await;
    }
    accepted(&r.step(wash, "packed", &[])).await;
}

#[laravel::test]
async fn f021_schema_a_name_belongs_to_a_sale_and_changes_only_with_an_order(_app: Application) {
    let r = rows().await;
    let without = r.sold("service", &[]).await.sale;
    for wrong in [
        "''",
        "' Maria'",
        "'Maria '",
        &quoted("x".repeat(41)),
        "NULL",
    ] {
        refused(&r.name(without, &[("name", wrong)])).await;
    }
    refused(&r.name(without, &[("shop_id", &quoted(r.other.id))])).await;
    refused(&r.name(uuid7(), &[])).await;
    accepted(&r.name(without, &[("name", &quoted("x".repeat(40)))])).await;
    refused(&r.name(without, &[])).await;
    refused("UPDATE sale_names SET name = 'Ben'").await;

    let with = r.sold("washer", &[]).await.sale;
    r.ordered(with).await;
    accepted(&r.name(with, &[])).await;
    let of =
        |sale: Uuid, set: &str| format!("UPDATE sale_names SET {set} WHERE sale_id = '{sale}'");
    accepted(&of(with, "name = 'Ben', ts_ms = 6")).await;
    let second = r.sold("washer", &[]).await.sale;
    r.ordered(second).await;
    refused(&of(with, &format!("sale_id = '{second}'"))).await;
    assert_eq!(run("DELETE FROM sale_names").await, Ok(2));
}

#[laravel::test]
async fn f021_schema_a_photo_belongs_to_a_line_or_a_part_of_its_sale(_app: Application) {
    let r = rows().await;
    let shoes = r.sold("service", &[]).await;
    let (package, part) = r.packed("service", &[]).await;
    let (_, other_part) = r.packed("service", &[]).await;
    let part_id = quoted(part);

    accepted(&r.photo(shoes, "a", &[])).await;
    accepted(&r.photo(package, "a", &[("sale_part_id", &part_id)])).await;
    let mixed = Sold {
        sale: shoes.sale,
        line: package.line,
    };
    refused(&r.photo(mixed, "b", &[])).await;
    refused(&r.photo(shoes, "b", &[("position", "2"), ("sale_part_id", &part_id)])).await;
    let other_part = quoted(other_part);
    refused(&r.photo(
        package,
        "b",
        &[("position", "2"), ("sale_part_id", &other_part)],
    ))
    .await;
    let other_shop = quoted(r.other.id);
    refused(&r.photo(shoes, "b", &[("position", "2"), ("shop_id", &other_shop)])).await;
}

#[laravel::test]
async fn f021_schema_a_line_or_a_part_has_five_different_photos_taken_before_the_sale(
    _app: Application,
) {
    let r = rows().await;
    let shoes = r.sold("service", &[]).await;
    let (package, part) = r.packed("service", &[]).await;
    let part = quoted(part);
    for (sold, of) in [(shoes, "NULL"), (package, part.as_str())] {
        let photo = |letter: &str, position: &str, taken: &str| {
            let changes = [
                ("sale_part_id", of),
                ("position", position),
                ("taken_ms", taken),
            ];
            r.photo(sold, letter, &changes)
        };
        for wrong in ["0", "6", "NULL"] {
            refused(&photo("a", wrong, "4")).await;
        }
        refused(&photo("a", "1", "6")).await;
        accepted(&photo("a", "1", "5")).await;
        refused(&photo("b", "1", "4")).await;
        refused(&photo("a", "2", "4")).await;
        for (letter, position) in [("b", "2"), ("c", "3"), ("d", "4"), ("e", "5")] {
            accepted(&photo(letter, position, "4")).await;
        }
    }
    let short = quoted("a".repeat(63));
    let other = r.sold("service", &[]).await;
    refused(&r.photo(other, "a", &[("sha256", &short)])).await;
    accepted(&r.photo(other, "a", &[])).await;

    refused("UPDATE service_photos SET taken_ms = 1").await;
    refused("DELETE FROM service_photos").await;
}

#[laravel::test]
async fn f021_schema_the_file_of_a_photo_can_only_be_marked_erased_once(_app: Application) {
    let r = rows().await;
    let shoes = r.sold("service", &[]).await;
    let photo = uuid7();
    accepted(&r.photo(shoes, "a", &[("id", &quoted(photo))])).await;

    refused(&r.file(uuid7(), &[])).await;
    refused(&r.file(photo, &[("shop_id", &quoted(r.other.id))])).await;
    for wrong in [
        ("bytes", "0"),
        ("bytes", "307201"),
        ("small_bytes", "0"),
        ("small_bytes", "20481"),
        ("arrived_ms", "NULL"),
        ("erased_ms", "8"),
    ] {
        refused(&r.file(photo, &[wrong])).await;
    }
    accepted(&r.file(photo, &[("bytes", "307200"), ("small_bytes", "20480")])).await;
    refused(&r.file(photo, &[])).await;

    let set = |what: &str| format!("UPDATE service_photo_files SET {what}");
    for wrong in ["bytes = 1", "erased_ms = 9, bytes = 1", "erased_ms = NULL"] {
        refused(&set(wrong)).await;
    }
    accepted(&set("erased_ms = 9")).await;
    refused(&set("erased_ms = 10")).await;
    refused(&set("erased_ms = NULL")).await;
    refused("DELETE FROM service_photo_files").await;
}
