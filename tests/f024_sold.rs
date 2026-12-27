//! 024 research R1: what a sale really sold, with what was taken with each single item, also when
//! that was added to an order later. The app reads the same fixture.

use crate::f024_common;

use std::collections::HashMap;

use app::models::{
    CatalogueItem, ItemKind, LineSpec, MachineKind, Order, OrderAddition, Payment, Sale, SaleAddOn,
    SaleLine, SaleLinePart, Shift, Shop, SoldItem, User,
};
use f024_common::f021::f018::f014::{hour, key, laundry, opening, outcomes};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
    with_add_ons: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    lines: Vec<Line>,
    sold: Vec<Sold>,
    washes: Vec<String>,
}

#[derive(Deserialize)]
struct Line {
    name: String,
    kind: ItemKind,
    quantity: i64,
    #[serde(default)]
    parts: Vec<Part>,
    #[serde(default)]
    add_ons: Vec<AddOn>,
}

#[derive(Deserialize)]
struct Part {
    name: String,
    kind: ItemKind,
    quantity: i64,
}

#[derive(Deserialize)]
struct AddOn {
    piece: i64,
    name: String,
    kind: ItemKind,
    quantity: i64,
    #[serde(default)]
    tracked: bool,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Sold {
    name: String,
    quantity: i64,
    package: Option<String>,
    with: Option<String>,
    piece: Option<i64>,
}

impl From<&SoldItem> for Sold {
    fn from(item: &SoldItem) -> Self {
        Self {
            name: item.name.clone(),
            quantity: item.quantity,
            package: item.package.as_ref().map(|p| p.name.clone()),
            with: item.taken_with.as_ref().map(|t| t.name.clone()),
            piece: item.taken_with.as_ref().map(|t| t.piece),
        }
    }
}

struct Seller {
    shop: Shop,
    owner: User,
    items: HashMap<String, Uuid>,
}

impl Seller {
    async fn item(&mut self, name: &str, kind: ItemKind) -> Uuid {
        if let Some(id) = self.items.get(name) {
            return *id;
        }
        let known = name.to_owned();
        let item = CatalogueItem::factory().of(kind);
        let item = item.state(move |item, _| item.name(&known));
        let item = item.recycle(&self.shop).create().await.unwrap();
        self.items.insert(name.to_owned(), item.id);
        item.id
    }

    async fn sell(&mut self, lines: &[Line]) -> Sale {
        let mut specs = Vec::new();
        for line in lines {
            specs.push(LineSpec {
                item_id: self.item(&line.name, line.kind).await,
                item_name: line.name.clone(),
                item_kind: line.kind,
                quantity: line.quantity,
                unit_price_minor: 1_000,
            });
        }
        let sale = Sale::factory().no_shift().lines(specs);
        let sale = sale.recycle(&self.shop).recycle(&self.owner);
        let sale = sale.create().await.unwrap();
        for (stored, line) in sale.lines().await.unwrap().iter().zip(lines) {
            for (part_no, part) in (1..).zip(&line.parts) {
                create!(SaleLinePart {
                    shop_id: sale.shop_id,
                    sale_line_id: stored.id,
                    part_no,
                    item_id: self.item(&part.name, part.kind).await,
                    item_name: part.name.clone(),
                    item_kind: part.kind,
                    quantity: part.quantity,
                    unit_price_minor: 500,
                })
                .await
                .unwrap();
            }
            for (place, add_on) in (1..).zip(&line.add_ons) {
                create!(SaleAddOn {
                    shop_id: sale.shop_id,
                    sale_id: sale.id,
                    sale_line_id: stored.id,
                    piece: add_on.piece,
                    place,
                    item_id: self.item(&add_on.name, add_on.kind).await,
                    item_name: add_on.name.clone(),
                    item_kind: add_on.kind,
                    quantity: add_on.quantity,
                    unit_price_minor: 700,
                    tracked: add_on.tracked,
                })
                .await
                .unwrap();
            }
        }
        sale
    }
}

#[laravel::test]
async fn f024_sc005_every_sale_is_read_with_what_was_taken_with_each_item(_app: Application) {
    let mut seller = Seller {
        shop: Shop::factory().create().await.unwrap(),
        owner: User::factory().create().await.unwrap(),
        items: HashMap::new(),
    };
    let fixture = include_str!("fixtures/sold_items.json");
    let cases = serde_json::from_str::<Fixture>(fixture).unwrap();
    let cases = cases.cases.into_iter().chain(cases.with_add_ons);
    let cases: Vec<Case> = cases.collect();
    let mut with_some = 0;
    for case in &cases {
        let sale = seller.sell(&case.lines).await;
        let items = SoldItem::of_sale(sale.id).await.unwrap();
        let read: Vec<Sold> = items.iter().map(Sold::from).collect();
        assert_eq!(read, case.sold, "{}", case.name);
        let washes = SoldItem::runs(&items, MachineKind::Washer);
        assert_eq!(washes, case.washes, "{}", case.name);
        for item in items.iter().filter(|i| i.taken_with.is_some()) {
            with_some += 1;
            assert_eq!(item.amount_minor, 700 * item.quantity, "{}", case.name);
            assert!(item.package.is_none() && item.part_id.is_none());
        }
    }
    assert_eq!(with_some, 3);
}

/// What was added later is in its own sale, taken with a line of the first one, and Item totals has
/// the money of both.
#[laravel::test]
async fn f024_sc005_an_extra_sale_has_only_what_it_added(app: Application) {
    let (kit, ana, at) = hour(&app).await;
    let sale = laundry(&kit, 1, 1, 2, 0);
    let records = [
        ana.record(1, "shift_open", at, opening()),
        ana.record(2, "sale", at + 1, sale),
    ];
    let sent = outcomes(&app, &records).await;
    assert_eq!(sent, ["stored", "stored"]);
    let first = Sale::recorded_on(kit.phone.id, &key(2))
        .await
        .unwrap()
        .unwrap();
    let order = Order::query().first_or_fail().await.unwrap();
    let line = first.lines().await.unwrap().remove(0);
    let shift = Shift::open_in(kit.pos.shop.id).await.unwrap().unwrap();
    let extra = Sale::factory().recycle(&shift);
    let extra = extra.recycle(&kit.pos.shop).recycle(&kit.pos.owner);
    let extra = extra.state(move |s, _| s.ts_ms(at + 2).total_minor(25_000).payment(Payment::Cash));
    let extra = extra.create().await.unwrap();
    create!(OrderAddition {
        sale_id: extra.id,
        shop_id: extra.shop_id,
        order_id: order.id,
    })
    .await
    .unwrap();
    create!(SaleAddOn {
        shop_id: extra.shop_id,
        sale_id: extra.id,
        sale_line_id: line.id,
        piece: 2,
        place: 1,
        item_id: kit.service.id,
        item_name: "Shoe cleaning",
        item_kind: ItemKind::Service,
        quantity: 1,
        unit_price_minor: 25_000,
    })
    .await
    .unwrap();

    let sold = SoldItem::of_sales([extra.id, first.id]).await.unwrap();
    assert_eq!(sold[&first.id].len(), 1);
    assert_eq!(sold[&first.id][0].name, "Wash");
    let [added] = sold[&extra.id].as_slice() else {
        panic!("{:?}", sold[&extra.id]);
    };
    let with = added.taken_with.as_ref().unwrap();
    assert_eq!(
        (with.name.as_str(), with.piece, with.pieces),
        ("Wash", 2, 2)
    );
    // Asked for alone, nothing of the first sale comes with it.
    let alone = SoldItem::of_sales([extra.id]).await.unwrap();
    assert_eq!(alone.keys().collect::<Vec<_>>(), [&extra.id]);

    let totals = Sale::item_totals(kit.pos.shop.id, None, None)
        .await
        .unwrap();
    for rows in [&totals.as_sold, &totals.by_item] {
        let of = |name: &str| rows.iter().find(|r| r.name == name).unwrap().amount_minor;
        assert_eq!((of("Wash"), of("Shoe cleaning")), (12_000, 25_000));
    }
    assert_eq!(SaleLine::query().count().await.unwrap(), 1);
}
