//! 024 US6: a sale with add-ons that waited on a tablet is stored as it was right when it was made,
//! and one that never was right waits for the owner.

use crate::f024_common;

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_asks::AskedChanges;
use app::actions::item_ways::WayChanges;
use app::models::{CatalogueItem, ItemKind, PhoneRecord, SaleAddOn, SoldAs, StockEntry};
use app::services::{phone_ledger, sales_ledger};
use app::support::{Money, now_ms};
use f024_common::f018::f014::f010::f003::{count, last_sale};
use f024_common::f018::f014::f010::refused;
use f024_common::f018::f014::{Kit, MINUTE, Signed, hour, key, opening, outcomes};
use f024_common::f018::{ON_HAND, in_cash, line};
use f024_common::f021::asking;
use f024_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Ana's open shift, and the time from which sales can be made. All is offered since the hour began.
struct Late {
    kit: Kit,
    ana: Signed,
    care: Care,
    from: i64,
}

async fn late(app: &Application) -> Late {
    let (kit, ana, from) = hour(app).await;
    let care = care(&kit).await;
    let all = [&care.water, &care.sole, &care.laces, &care.rush];
    offer(&kit, &care.deep, &all).await;
    offer(&kit, &care.full, &[&care.rush]).await;
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    Late {
        kit,
        ana,
        care,
        from,
    }
}

impl Late {
    fn sale(&self, seq: i64, minute: i64, lines: &[Value]) -> Value {
        let mut sale = in_cash(lines);
        sale["shift"] = json!({ "key": key(1) });
        // Only what the queue follows makes an order.
        if lines.iter().any(|line| line["tracked"] == true) {
            sale["order_number"] = json!(seq);
        }
        self.ana
            .record(seq, "sale", self.from + minute * MINUTE, sale)
    }

    fn deep(&self, add_ons: &[Value]) -> Value {
        let deep = line(&self.care.deep, 2, DEEP, &[]);
        with_add_ons(asking(deep, "optional", "no", true), add_ons)
    }

    fn premium_with_sole(&self) -> Value {
        let premium = line(&self.care.premium, 1, 49_900, &[]);
        let premium = asking(premium, "optional", "no", true);
        with_add_ons(premium, &[taken(1, &self.care.sole, 1, SOLE)])
    }

    /// The owner saves `changes` on `item` after every sale.
    async fn later(&self, item: &CatalogueItem, changes: ItemChanges) {
        let item = CatalogueItem::find_or_fail(item.id).await.unwrap();
        let saved = catalogue_items::update(self.kit.pos.owner.id, &item, changes, now_ms());
        saved.await.unwrap();
    }

    async fn sold_as(&self, item: &CatalogueItem, sold: SoldAs) {
        let way = WayChanges {
            sold: Some(sold),
            one_only: None,
        };
        let changes = ItemChanges {
            way,
            ..ItemChanges::default()
        };
        self.later(item, changes).await;
    }

    /// Sends `sale`, which is held for `reason`; the page of what is held.
    async fn held(&self, app: &Application, sale: Value, reason: &str) -> AssertablePage {
        let sales = count("sales").await;
        assert_eq!(outcomes(app, &[sale]).await, [reason]);
        assert_eq!(count("sales").await, sales);
        let page = owner_page(app, &self.kit, "/held").await;
        page.equals("open.0.reason", reason);
        page
    }

    async fn accepted(&self, app: &Application) {
        let records = PhoneRecord::query().filter(PhoneRecord::held_reason.is_not_null());
        let record = records.first_or_fail().await.unwrap();
        app.post(format!("/held/{}/decision", record.id))
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.path("/held"))
            .form([("outcome", "accept"), ("reason", "Asked ana")])
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("success", "Accepted. It counts from now on.");
    }
}

async fn bought() -> Vec<(i64, String, i64, i64)> {
    let all = SaleAddOn::of([last_sale().await.id]).await.unwrap();
    let all = SaleAddOn::by_line(all).into_values().flatten();
    all.map(|a| (a.piece, a.item_name, a.quantity, a.unit_price_minor))
        .collect()
}

async fn ledgers_agree() {
    assert!(phone_ledger::check().await.unwrap().is_none());
    assert!(sales_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f024_as6_2_a_sale_keeps_the_offer_and_the_price_it_was_made_with(app: Application) {
    let l = Box::pin(late(&app)).await;
    let add_ons = [
        taken(1, &l.care.sole, 1, SOLE),
        taken(2, &l.care.laces, 3, LACES),
    ];
    let sale = l.sale(2, 1, &[l.deep(&add_ons)]);
    let nothing = ItemChanges {
        add_ons: Some(Vec::new()),
        ..ItemChanges::default()
    };
    l.later(&l.care.deep, nothing).await;
    let dearer = ItemChanges {
        price: Some(Money(9_900)),
        ..ItemChanges::default()
    };
    l.later(&l.care.laces, dearer).await;
    let one = ItemChanges {
        way: WayChanges {
            sold: None,
            one_only: Some(true),
        },
        ..ItemChanges::default()
    };
    l.later(&l.care.laces, one).await;
    let retired = ItemChanges {
        active: Some(false),
        ..ItemChanges::default()
    };
    l.later(&l.care.sole, retired).await;

    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let stored = last_sale().await;
    assert_eq!(stored.total_minor, 2 * DEEP + SOLE + 3 * LACES);
    let sold = [
        (1, "Sole Unyellowing".to_owned(), 1, SOLE),
        (2, "Laces".to_owned(), 3, LACES),
    ];
    assert_eq!(bought().await, sold);
    let on_hand = StockEntry::on_hand_all(l.kit.pos.shop.id).await.unwrap();
    assert_eq!(on_hand[&l.care.laces.id], ON_HAND - 3);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as6_3_an_add_on_that_was_never_offered_waits_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let premium = l.premium_with_sole();
    let page = l
        .held(&app, l.sale(2, 1, &[premium]), "unknown_parts")
        .await;
    page.equals("open.0.wrong_parts.item", "Sole Unyellowing")
        .equals("open.0.wrong_parts.why", "offer")
        .equals("open.0.wrong_parts.taken_with", "Premium Cleaning")
        .equals("open.0.content.total.minor", 49_900 + SOLE)
        .equals(
            "open.0.content.lines.0.add_ons.0.item_name",
            "Sole Unyellowing",
        )
        .equals("open.0.content.lines.0.add_ons.0.piece", 1)
        .equals("open.0.content.lines.0.add_ons.0.quantity", 1)
        .equals("open.0.content.lines.0.add_ons.0.unit_price.minor", SOLE);

    l.accepted(&app).await;
    assert_eq!(last_sale().await.total_minor, 49_900 + SOLE);
    let sold = [(1, "Sole Unyellowing".to_owned(), 1, SOLE)];
    assert_eq!(bought().await, sold);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as6_3_more_than_one_of_what_was_always_one_only_waits(app: Application) {
    let l = Box::pin(late(&app)).await;
    let sale = l.sale(2, 1, &[l.deep(&[taken(1, &l.care.sole, 2, SOLE)])]);
    l.held(&app, sale, "unknown_parts")
        .await
        .equals("open.0.wrong_parts.item", "Sole Unyellowing")
        .equals("open.0.wrong_parts.why", "offer");
}

#[laravel::test]
async fn f024_as6_3_an_offer_from_after_the_sale_does_not_count(app: Application) {
    let l = Box::pin(late(&app)).await;
    let sole = ItemChanges {
        add_ons: Some(vec![l.care.sole.id]),
        ..ItemChanges::default()
    };
    l.later(&l.care.premium, sole).await;
    let premium = l.premium_with_sole();
    l.held(&app, l.sale(2, 1, &[premium]), "unknown_parts")
        .await;
}

#[laravel::test]
async fn f024_as6_3_a_price_that_an_add_on_never_had_waits_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let sale = l.sale(2, 1, &[l.deep(&[taken(1, &l.care.sole, 1, 14_000)])]);
    l.held(&app, sale, "unknown_price")
        .await
        .equals("open.0.wrong_price.item", "Sole Unyellowing")
        .equals("open.0.wrong_price.price.minor", 14_000);
    l.accepted(&app).await;
    assert_eq!(last_sale().await.total_minor, 2 * DEEP + 14_000);
    ledgers_agree().await;
}

/// An item that is Add-on only since it was added.
async fn never_alone(l: &Late) -> CatalogueItem {
    let new = NewItem {
        name: "Glow Laces".to_owned(),
        kind: ItemKind::Service,
        price: Some(Money(5_000)),
        unit: None,
        opening: None,
        low_stock: None,
        icon: None,
        colour: None,
        asked: AskedChanges::default(),
        way: WayChanges {
            sold: Some(SoldAs::AddOn),
            one_only: None,
        },
        add_ons: None,
        uses: None,
        parts: None,
        left_out: None,
        pack: None,
    };
    let (owner, shop) = (l.kit.pos.owner.id, l.kit.pos.shop.id);
    let added = catalogue_items::create(owner, shop, new, l.from).await;
    added.unwrap()
}

/// SC-006: only a sale from before the setting, or one that the owner accepts, has an item on its own
/// that is not sold alone.
#[laravel::test]
async fn f024_sc006_nothing_is_sold_alone_against_its_setting(app: Application) {
    let l = Box::pin(late(&app)).await;
    let glow = never_alone(&l).await;
    let (sole, ariel) = (&l.care.sole, &l.care.shelf.ariel);
    let before = [
        l.sale(2, 1, &[line(sole, 1, SOLE, &[])]),
        l.sale(3, 2, &[line(ariel, 1, 1_500, &[])]),
    ];
    l.sold_as(sole, SoldAs::AddOn).await;
    l.sold_as(ariel, SoldAs::Choice).await;
    assert_eq!(outcomes(&app, &before).await, ["stored", "stored"]);

    for (item, price) in [(sole, SOLE), (ariel, 1_500), (&glow, 5_000)] {
        let mut now = in_cash(&[line(item, 1, price, &[])]);
        now["shift"] = json!({ "key": key(1) });
        let answer = refused(&app, &l.ana.token, "sale", now, "price_changed").await;
        let message = format!("{} is not sold on its own any more.", item.name);
        assert_eq!(answer["errors"]["lines.0.item_id"][0], message);
    }
    assert_eq!(count("sales").await, 2);

    let sale = l.sale(4, 3, &[line(&glow, 1, 5_000, &[])]);
    l.held(&app, sale, "unknown_parts")
        .await
        .equals("open.0.wrong_parts.item", "Glow Laces")
        .equals("open.0.wrong_parts.why", "alone")
        .equals("open.0.wrong_parts.taken_with", Value::Null);
    l.accepted(&app).await;
    assert_eq!(last_sale().await.total_minor, 5_000);
    ledgers_agree().await;
}
