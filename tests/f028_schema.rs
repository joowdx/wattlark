//! 028 data-model.md: what the database itself refuses about queues, their steps, the things that a
//! mark takes, and the queue of what is sold.

use crate::f003_common;

use app::models::{CatalogueItem, ItemKind, LineSpec, OwnQueue, Sale, SaleLine, Shift, Shop};
use f003_common::ledger::{refused, run};
use f003_common::sql::{Values, accepted, insert, quoted};
use f003_common::{Pos, past_sale, pos};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

type Changes<'a> = &'a [(&'a str, &'a str)];

/// The kit with an order of three cleanings and one of a wash.
struct Rows {
    pos: Pos,
    shoes: CatalogueItem,
    order: Uuid,
    line: Uuid,
    other_line: Uuid,
}

async fn rows() -> Rows {
    let pos = pos().await;
    let shoes = CatalogueItem::factory().recycle(&pos.shop).service();
    let queue = pos.shop.id;
    let shoes = shoes.state(move |item, _| item.tracked(true).queue_id(Some(queue)));
    let shoes = shoes.priced(25_000, pos.owner.id).create().await.unwrap();
    let washed = past_sale(&pos, &pos.wash, 6_000).await;
    let shift = Shift::find_or_fail(washed.shift_id.unwrap()).await.unwrap();
    let spec = LineSpec {
        item_id: shoes.id,
        item_name: shoes.name.clone(),
        item_kind: ItemKind::Service,
        quantity: 3,
        unit_price_minor: 25_000,
    };
    let sale = Sale::factory()
        .recycle(&pos.shop)
        .recycle(&shift)
        .recycle(&pos.owner);
    let sale = sale.lines(vec![spec]).create().await.unwrap();
    let line = async |sale: &Sale| {
        let line = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
        line.first_or_fail().await.unwrap().id
    };
    let (line, other_line) = (line(&sale).await, line(&washed).await);
    let (order, number, shop) = (uuid7(), uuid7(), pos.shop.id);
    accepted(&format!(
        "INSERT INTO order_numbers (id, shop_id, number, given_ms) VALUES ('{number}', '{shop}', 901, 5)"
    ))
    .await;
    accepted(&format!(
        "INSERT INTO orders (id, shop_id, sale_id, number_id, number)
         VALUES ('{order}', '{shop}', '{}', '{number}', 901)",
        sale.id
    ))
    .await;
    Rows {
        pos,
        shoes,
        order,
        line,
        other_line,
    }
}

impl Rows {
    fn shop(&self) -> Uuid {
        self.pos.shop.id
    }

    fn queue(&self, id: Uuid, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop())),
            ("name", "'Shoes'".to_owned()),
            ("place", "2".to_owned()),
            ("created_ms", "5".to_owned()),
        ];
        insert("queues", &row, changes)
    }

    fn step(&self, id: Uuid, queue: Uuid, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(id)),
            ("queue_id", quoted(queue)),
            ("shop_id", quoted(self.shop())),
            ("name", "'Drying'".to_owned()),
            ("place", "2".to_owned()),
            ("created_ms", "5".to_owned()),
        ];
        insert("queue_steps", &row, changes)
    }

    fn entry(&self, id: Uuid, step: &str, changes: Changes) -> String {
        let row: Values = vec![
            ("id", quoted(id)),
            ("shop_id", quoted(self.shop())),
            ("order_id", quoted(self.order)),
            ("step", quoted(step)),
            ("user_id", quoted(self.pos.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
            ("submit_key", quoted(laravel::str::random(32))),
            ("position", "1".to_owned()),
        ];
        insert("queue_entries", &row, changes)
    }

    /// Single item 1 of the cleanings.
    fn thing(&self, entry: Uuid, changes: Changes) -> String {
        let row = vec![
            ("entry_id", quoted(entry)),
            ("no", "1".to_owned()),
            ("shop_id", quoted(self.shop())),
            ("sale_line_id", quoted(self.line)),
            ("piece", "1".to_owned()),
        ];
        insert("entry_things", &row, changes)
    }

    /// A stored mark `started` in the first queue.
    async fn started(&self) -> Uuid {
        let id = uuid7();
        let queue = quoted(self.shop());
        let of = [("queue_id", queue.as_str())];
        accepted(&self.entry(id, "started", &of)).await;
        id
    }
}

#[laravel::test]
async fn f028_schema_each_shop_starts_with_a_queue_of_its_own(_app: Application) {
    let r = rows().await;
    for shop in [r.shop(), r.pos.other_shop.id] {
        let queues = OwnQueue::all_of(shop).await.unwrap();
        assert_eq!(queues.len(), 1);
        assert_eq!(
            (queues[0].queue.id, queues[0].queue.name.as_str()),
            (shop, "Services")
        );
        let steps: Vec<_> = queues[0].steps.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(steps, ["To do", "In progress"]);
    }
}

#[laravel::test]
async fn f028_schema_the_queues_in_use_have_names_of_their_own(_app: Application) {
    let r = rows().await;
    let shoes = uuid7();
    accepted(&r.queue(shoes, &[])).await;
    let other = quoted(r.pos.other_shop.id);
    let long = quoted("x".repeat(21));
    for wrong in [
        ("name", "'SHOES'"),
        ("name", "''"),
        ("name", "' Bags'"),
        ("name", &long),
        ("name", "NULL"),
        ("place", "0"),
        ("created_ms", "NULL"),
        ("shop_id", "'none'"),
    ] {
        let mut changes = vec![("name", "'Bags'")];
        changes.push(wrong);
        refused(&r.queue(uuid7(), &changes)).await;
    }
    accepted(&r.queue(uuid7(), &[("shop_id", &other)])).await;
    for sql in [
        format!("DELETE FROM queues WHERE id = '{shoes}'"),
        format!("UPDATE queues SET shop_id = {other} WHERE id = '{shoes}'"),
    ] {
        refused(&sql).await;
    }
    accepted(&format!(
        "UPDATE queues SET removed_ms = 9 WHERE id = '{shoes}'"
    ))
    .await;
    for set in ["removed_ms = NULL", "name = 'Bags'"] {
        refused(&format!("UPDATE queues SET {set} WHERE id = '{shoes}'")).await;
    }
    accepted(&r.queue(uuid7(), &[])).await;
}

#[laravel::test]
async fn f028_schema_the_first_step_stays_and_a_removed_one_knows_its_place(_app: Application) {
    let r = rows().await;
    let shop = r.shop();
    let drying = uuid7();
    accepted(&r.step(drying, shop, &[])).await;
    let (other, itself) = (quoted(r.pos.other_shop.id), quoted(uuid7()));
    let long = quoted("x".repeat(21));
    for wrong in [
        ("place", "0"),
        ("place", "-1"),
        ("name", "''"),
        ("name", "'Drying '"),
        ("name", &long),
        ("removed_ms", "9"),
        ("before_id", &quoted(shop)),
        ("shop_id", &other),
        ("queue_id", &other),
        ("queue_id", "'none'"),
    ] {
        refused(&r.step(uuid7(), shop, &[wrong])).await;
    }
    let of = |set: &str, step: &str| format!("UPDATE queue_steps SET {set} WHERE id = {step}");
    let drying = quoted(drying);
    let first = format!("(SELECT id FROM queue_steps WHERE queue_id = '{shop}' AND place = 0)");
    let gone = |before: &str| format!("removed_ms = 9, before_id = {before}");
    for (set, step) in [
        ("place = 3".to_owned(), first.as_str()),
        (gone(&quoted(shop)), &first),
        ("place = 0".to_owned(), &drying),
        ("removed_ms = 9".to_owned(), &drying),
        (gone(&drying), &drying),
        (gone(&other), &drying),
        (gone(&itself), &drying),
        (format!("queue_id = {other}, shop_id = {other}"), &drying),
    ] {
        refused(&of(&set, step)).await;
    }
    accepted(&of("name = 'Waiting'", &first)).await;
    accepted(&of(&gone(&quoted(shop)), &drying)).await;
    for set in ["name = 'x'", "removed_ms = NULL, before_id = NULL"] {
        refused(&of(set, &drying)).await;
    }
    refused(&format!("DELETE FROM queue_steps WHERE id = {drying}")).await;
}

#[laravel::test]
async fn f028_schema_only_what_is_followed_has_a_queue_and_one_of_its_shop(_app: Application) {
    let r = rows().await;
    let (own, other) = (r.shop(), r.pos.other_shop.id);
    let item = |tracked: i64, queue: Uuid| {
        format!(
            "UPDATE catalogue_items SET tracked = {tracked}, queue_id = '{queue}' WHERE id = '{}'",
            r.shoes.id
        )
    };
    refused(&item(0, own)).await;
    refused(&item(1, other)).await;
    refused(&item(1, uuid7())).await;
    accepted(&item(1, own)).await;

    let columns = "shop_id, sale_id, item_id, item_name, item_kind, quantity, unit_price_minor,
        line_total_minor";
    let sold = |no: i64, tracked: i64, queue: Uuid| {
        format!(
            "INSERT INTO sale_lines (id, line_no, tracked, queue_id, {columns})
             SELECT '{}', {no}, {tracked}, '{queue}', {columns} FROM sale_lines WHERE id = '{}'",
            uuid7(),
            r.line
        )
    };
    refused(&sold(2, 0, own)).await;
    refused(&sold(2, 1, other)).await;
    accepted(&sold(2, 1, own)).await;
}

#[laravel::test]
async fn f028_schema_a_mark_names_steps_of_its_own_queue(_app: Application) {
    let r = rows().await;
    let own = quoted(r.shop());
    let other = quoted(r.pos.other_shop.id);
    let first = OwnQueue::all_of(r.shop()).await.unwrap();
    let first = quoted(first[0].first_step().unwrap().id);
    let in_own = ("queue_id", own.as_str());
    let whole = [
        in_own,
        ("from_step_id", first.as_str()),
        ("to_step_id", own.as_str()),
        ("step_name", "'In progress'"),
    ];
    accepted(&r.entry(uuid7(), "started", &whole)).await;
    let wrong: [(&str, &[(&str, &str)]); 9] = [
        ("released", &[in_own]),
        ("started", &[("queue_id", &other)]),
        ("started", &[("from_step_id", &first)]),
        ("started", &[("step_name", "'x'")]),
        ("started", &[in_own, ("from_step_id", &other)]),
        ("started", &[in_own, ("to_step_id", &other)]),
        ("finished", &[in_own, ("to_step_id", &own)]),
        ("started", &[in_own, ("leaves_some", "1")]),
        ("released", &[("leaves_some", "2")]),
    ];
    for (step, changes) in wrong {
        refused(&r.entry(uuid7(), step, changes)).await;
    }
    accepted(&r.entry(uuid7(), "released", &[("leaves_some", "1")])).await;
}

#[laravel::test]
async fn f028_schema_a_mark_takes_each_thing_of_its_order_once(_app: Application) {
    let r = rows().await;
    let started = r.started().await;
    accepted(&r.thing(started, &[])).await;
    let other_line = quoted(r.other_line);
    let other_shop = quoted(r.pos.other_shop.id);
    for wrong in [
        ("piece", "1"),
        ("piece", "0"),
        ("piece", "4"),
        ("piece", "NULL"),
        ("sale_line_id", other_line.as_str()),
        ("sale_line_id", "NULL"),
        ("sale_part_id", "'none'"),
        ("shop_id", &other_shop),
    ] {
        let mut changes = vec![("no", "2"), ("piece", "2")];
        changes.push(wrong);
        refused(&r.thing(started, &changes)).await;
    }
    refused(&r.thing(started, &[("piece", "2")])).await;
    accepted(&r.thing(started, &[("no", "2"), ("piece", "2")])).await;
    refused("UPDATE entry_things SET piece = 3").await;
    refused("DELETE FROM entry_things").await;
}

#[laravel::test]
async fn f028_schema_only_a_release_takes_a_wash_or_a_dry(_app: Application) {
    let r = rows().await;
    let run_of = |no: &'static str| {
        [
            ("no", no),
            ("sale_line_id", "NULL"),
            ("piece", "NULL"),
            ("run_kind", "'washer'"),
            ("run_no", "1"),
        ]
    };
    let (started, released, old) = (r.started().await, uuid7(), uuid7());
    refused(&r.thing(started, &run_of("1"))).await;
    accepted(&r.entry(released, "released", &[("leaves_some", "1")])).await;
    accepted(&r.thing(released, &run_of("1"))).await;
    refused(&r.thing(released, &run_of("2"))).await;
    for wrong in [("run_no", "NULL"), ("run_no", "0"), ("run_kind", "'iron'")] {
        let mut changes = run_of("2").to_vec();
        changes.push(wrong);
        refused(&r.thing(released, &changes)).await;
    }
    // A mark from before 028 has no queue and takes everything.
    accepted(&r.entry(old, "started", &[])).await;
    refused(&r.thing(old, &[])).await;
}

#[laravel::test]
async fn f028_schema_the_order_of_kinds_has_all_five_once(_app: Application) {
    let r = rows().await;
    let set = |order: &str| {
        format!(
            "UPDATE shops SET kind_order = {order} WHERE id = '{}'",
            r.shop()
        )
    };
    for wrong in [
        "''",
        "'washer'",
        "'washer,dryer,package,service'",
        "'washer,washer,package,service,product'",
        "'washer,dryer,package,service,product,washer'",
        "'washer dryer package service product'",
    ] {
        refused(&set(wrong)).await;
    }
    accepted(&set("'product,service,package,dryer,washer'")).await;
    let shop = Shop::find_or_fail(r.shop()).await.unwrap();
    assert_eq!(shop.kinds()[0], ItemKind::Product);
    assert_eq!(run(&set("NULL")).await.unwrap(), 1);
}
