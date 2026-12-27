//! 018 US6: a package sold while the tablet had no connection is stored as it was sold, and one
//! that never was like that waits for the owner.

use crate::f018_common;

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_asks::AskedChanges;
use app::models::{
    CatalogueItem, HeldReason, ItemKind, PhoneRecord, Sale, SaleLinePart, StockEntry,
};
use app::services::{phone_ledger, sales_ledger};
use app::support::{Money, now_ms};
use f018_common::f014::f010::f003::ledger::{audit_catalogue, audit_stock};
use f018_common::f014::f010::f003::{count, last_sale};
use f018_common::f014::*;
use f018_common::*;
use laravel::str::Uuid;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const HELD: &str = "unknown_parts";

/// Ana's open shift, `Full`, and the time from which sales can be made.
struct Late {
    kit: Kit,
    ana: Signed,
    shelf: Shelf,
    full: CatalogueItem,
    from: i64,
}

async fn late(app: &Application) -> Late {
    let (kit, ana, from) = hour(app).await;
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    audit_stock(&kit.pos.owner, &kit.pos.shop).await;
    // At the clock's own time, which is the start of the hour.
    let shelf = shelf(&kit).await;
    let full = full(&kit, &shelf).await;
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    Late {
        kit,
        ana,
        shelf,
        full,
        from,
    }
}

impl Late {
    fn sale(&self, seq: i64, minute: i64, lines: &[Value]) -> Value {
        let mut sale = in_cash(lines);
        sale["shift"] = json!({ "key": key(1) });
        sale["order_number"] = json!(seq);
        self.ana
            .record(seq, "sale", self.from + minute * MINUTE, sale)
    }

    fn usual(&self) -> Value {
        let picks = [&self.shelf.ariel, &self.shelf.downy];
        fulls(&self.kit, &self.full, 1, picks)
    }

    /// The owner saves `changes` on `item` at the end of the hour, after every sale.
    async fn change(&self, item: &CatalogueItem, changes: ItemChanges) {
        let item = CatalogueItem::find_or_fail(item.id).await.unwrap();
        let saved = catalogue_items::update(self.kit.pos.owner.id, &item, changes, now_ms());
        saved.await.unwrap();
    }

    async fn on_hand(&self, item: &CatalogueItem) -> i64 {
        StockEntry::on_hand_all(self.kit.pos.shop.id).await.unwrap()[&item.id]
    }

    fn decide(&self, app: &Application, id: Uuid, outcome: &str) -> TestRequest {
        app.post(format!("/held/{id}/decision"))
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.path("/held"))
            .form([("outcome", outcome), ("reason", "Asked ana")])
            .follow_redirects()
    }
}

async fn parts_of(sale: &Sale) -> Vec<(String, i64)> {
    let lines = app::models::SaleLine::query();
    let lines = lines.filter(app::models::SaleLine::sale_id.eq(sale.id));
    let mut parts = SaleLinePart::of(&lines.get().await.unwrap()).await.unwrap();
    parts.sort_by_key(|p| p.part_no);
    let named = parts.into_iter().map(|p| (p.item_name, p.unit_price_minor));
    named.collect()
}

async fn held(seq: i64) -> PhoneRecord {
    let records = PhoneRecord::query().filter(PhoneRecord::record_key.eq(key(seq)));
    records.first_or_fail().await.unwrap()
}

#[laravel::test]
async fn f018_as6_2_a_sale_keeps_the_parts_and_price_it_was_sold_with(app: Application) {
    let l = Box::pin(late(&app)).await;
    let sale = l.sale(2, 1, &[l.usual()]);
    let changes = ItemChanges {
        price: Some(Money(20_000)),
        parts: Some(vec![part(&l.kit.pos.wash, 1), part(&l.shelf.tide, 1)]),
        ..ItemChanges::default()
    };
    l.change(&l.full, changes).await;

    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let stored = last_sale().await;
    assert_eq!(stored.total_minor, 18_000);
    let names: Vec<String> = parts_of(&stored).await.into_iter().map(|p| p.0).collect();
    assert_eq!(names, ["Wash", "Dry", "Ariel", "Downy"]);
    assert_eq!(l.on_hand(&l.shelf.ariel).await, ON_HAND - 1);
    assert_eq!(l.on_hand(&l.shelf.tide).await, ON_HAND);
}

#[laravel::test]
async fn f018_as6_3_parts_it_never_had_wait_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let picks = [&l.shelf.tide, &l.shelf.downy];
    let sale = l.sale(2, 1, &[fulls(&l.kit, &l.full, 1, picks)]);
    assert_eq!(outcomes(&app, &[sale]).await, [HELD]);
    assert_eq!(count("sales").await, 0);
    let record = held(2).await;
    assert_eq!(record.held_reason, Some(HeldReason::UnknownParts));

    let page = owner_page(&app, &l.kit, "held").await.assert_inertia();
    page.equals("open.0.reason", "unknown_parts")
        .equals("open.0.wrong_parts.item", "Full");

    l.decide(&app, record.id, "accept")
        .await
        .assert_inertia()
        .flash("success", "Accepted. It counts from now on.");
    let stored = last_sale().await;
    assert_eq!(stored.total_minor, 18_000);
    assert_eq!(l.on_hand(&l.shelf.tide).await, ON_HAND - 1);
    assert_eq!(l.on_hand(&l.shelf.ariel).await, ON_HAND);
    assert!(phone_ledger::check().await.unwrap().is_none());
    assert!(sales_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f018_as6_3_a_refused_one_counts_in_nothing(app: Application) {
    let l = Box::pin(late(&app)).await;
    let picks = [&l.shelf.tide, &l.shelf.downy];
    let sale = l.sale(2, 1, &[fulls(&l.kit, &l.full, 1, picks)]);
    assert_eq!(outcomes(&app, &[sale]).await, [HELD]);
    l.decide(&app, held(2).await.id, "refuse")
        .await
        .assert_inertia()
        .flash("success", "Refused. It counts in no total.");
    assert_eq!(count("sales").await, 0);
    assert_eq!(l.on_hand(&l.shelf.tide).await, ON_HAND);
    assert!(phone_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f018_as6_3_a_price_it_never_had_waits_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let mut line = l.usual();
    line["shown_minor"] = json!(17_000);
    let sale = l.sale(2, 1, &[line]);
    assert_eq!(outcomes(&app, &[sale]).await, ["unknown_price"]);
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f018_as6_3_parts_that_came_after_the_sale_do_not_count(app: Application) {
    let l = Box::pin(late(&app)).await;
    let changes = ItemChanges {
        parts: Some(vec![part(&l.kit.pos.wash, 1), part(&l.shelf.tide, 1)]),
        ..ItemChanges::default()
    };
    l.change(&l.full, changes).await;
    let parts = [holds(&l.kit.pos.wash, 1), holds(&l.shelf.tide, 1)];
    let sale = l.sale(2, 1, &[line(&l.full, 1, 18_000, &parts)]);
    assert_eq!(outcomes(&app, &[sale]).await, [HELD]);
}

#[laravel::test]
async fn f018_fr016_a_part_has_its_price_at_the_time_of_the_sale(app: Application) {
    let l = Box::pin(late(&app)).await;
    let sale = l.sale(2, 1, &[l.usual()]);
    let dearer = ItemChanges {
        price: Some(Money(2_500)),
        ..ItemChanges::default()
    };
    l.change(&l.shelf.ariel, dearer).await;
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let prices: Vec<i64> = parts_of(&last_sale().await)
        .await
        .into_iter()
        .map(|p| p.1)
        .collect();
    assert_eq!(prices, [6_000, 5_000, 1_500, 1_200]);
}

#[laravel::test]
async fn f018_fr016_a_part_without_a_price_yet_has_its_first(app: Application) {
    let l = Box::pin(late(&app)).await;
    let new = NewItem {
        name: "Bleach".to_owned(),
        kind: ItemKind::Product,
        price: Some(Money(700)),
        unit: Some("sachet".to_owned()),
        opening: Some(5),
        low_stock: None,
        icon: None,
        colour: None,
        asked: AskedChanges::default(),
        way: Default::default(),
        add_ons: None,
        uses: None,
        parts: None,
        left_out: None,
        pack: None,
    };
    let (owner, shop) = (l.kit.pos.owner.id, l.kit.pos.shop.id);
    let bleach = catalogue_items::create(owner, shop, new, now_ms())
        .await
        .unwrap();

    let picks = [&bleach, &l.shelf.downy];
    let sale = l.sale(2, 1, &[fulls(&l.kit, &l.full, 1, picks)]);
    assert_eq!(outcomes(&app, &[sale]).await, [HELD]);
    l.decide(&app, held(2).await.id, "accept")
        .await
        .assert_inertia();
    let parts = parts_of(&last_sale().await).await;
    assert_eq!(parts[2], ("Bleach".to_owned(), 700));
}
