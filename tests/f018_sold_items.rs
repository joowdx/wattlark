//! 018 research R1: what a sale really sold, worked out from its lines and the parts of its
//! packages. The app reads the same fixture.

use std::collections::HashMap;

use app::actions::sale_packages::{NewLinePart, fits};
use app::models::{
    CatalogueItem, ItemKind, LineSpec, MachineKind, PackagePart, PackagePartItem, PartSet, Sale,
    SaleLinePart, SetPart, Shop, SoldItem, User,
};
use app::support::now_ms;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    lines: Vec<Line>,
    sold: Vec<Sold>,
    washes: Vec<String>,
    dries: Vec<String>,
}

#[derive(Deserialize)]
struct Line {
    name: String,
    kind: ItemKind,
    quantity: i64,
    #[serde(default)]
    tracked: bool,
    #[serde(default)]
    parts: Vec<Part>,
}

#[derive(Deserialize)]
struct Part {
    name: String,
    kind: ItemKind,
    quantity: i64,
    choice: Option<String>,
    #[serde(default)]
    tracked: bool,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Sold {
    name: String,
    kind: ItemKind,
    quantity: i64,
    package: Option<String>,
    #[serde(default)]
    tracked: bool,
}

fn cases() -> Vec<Case> {
    let fixture = include_str!("fixtures/sold_items.json");
    serde_json::from_str::<Fixture>(fixture).unwrap().cases
}

/// A shop whose items are made the first time they are named.
struct Seller {
    shop: Shop,
    owner: User,
    items: HashMap<String, Uuid>,
}

impl Seller {
    async fn new() -> Self {
        Self {
            shop: Shop::factory().create().await.unwrap(),
            owner: User::factory().create().await.unwrap(),
            items: HashMap::new(),
        }
    }

    async fn item(&mut self, name: &str, kind: ItemKind, tracked: bool) -> Uuid {
        if let Some(id) = self.items.get(name) {
            return *id;
        }
        let known = name.to_owned();
        let item = CatalogueItem::factory()
            .of(kind)
            .state(move |item, _| item.name(&known).tracked(tracked))
            .recycle(&self.shop)
            .create()
            .await
            .unwrap();
        self.items.insert(name.to_owned(), item.id);
        item.id
    }

    async fn sell(&mut self, lines: &[Line]) -> Sale {
        let mut specs = Vec::new();
        for line in lines {
            specs.push(LineSpec {
                item_id: self.item(&line.name, line.kind, line.tracked).await,
                item_name: line.name.clone(),
                item_kind: line.kind,
                quantity: line.quantity,
                unit_price_minor: 1_000,
            });
        }
        let sale = Sale::factory()
            .no_shift()
            .lines(specs)
            .recycle(&self.shop)
            .recycle(&self.owner)
            .create()
            .await
            .unwrap();
        for (stored, line) in sale.lines().await.unwrap().iter().zip(lines) {
            // The last part is stored first: the list goes by its number.
            for (no, part) in (1..).zip(&line.parts).collect::<Vec<_>>().into_iter().rev() {
                let item_id = self.item(&part.name, part.kind, part.tracked).await;
                create!(SaleLinePart {
                    shop_id: sale.shop_id,
                    sale_line_id: stored.id,
                    part_no: no,
                    item_id,
                    item_name: part.name.clone(),
                    item_kind: part.kind,
                    quantity: part.quantity,
                    unit_price_minor: 500,
                    choice_name: part.choice.clone(),
                    tracked: part.tracked,
                })
                .await
                .unwrap();
            }
        }
        sale
    }
}

#[laravel::test]
async fn f018_sc004_every_sale_is_read_as_what_it_really_sold(_app: Application) {
    let mut seller = Seller::new().await;
    let cases = cases();
    let mut sales = Vec::new();
    for case in &cases {
        sales.push(seller.sell(&case.lines).await);
    }

    let together = SoldItem::of_sales(sales.iter().map(|s| s.id))
        .await
        .unwrap();
    assert_eq!(together.len(), cases.len());
    for (case, sale) in cases.iter().zip(&sales) {
        let items = &together[&sale.id];
        let read = items.iter().map(|item| Sold {
            name: item.name.clone(),
            kind: item.kind,
            quantity: item.quantity,
            package: item.package.as_ref().map(|p| p.name.clone()),
            tracked: item.tracked,
        });
        assert_eq!(read.collect::<Vec<_>>(), case.sold, "{}", case.name);
        assert!(
            items.iter().all(|i| i.item_id == seller.items[&i.name]
                && i.part_id.is_some() == i.package.is_some()),
            "{}",
            case.name
        );
        for (kind, names) in [
            (MachineKind::Washer, &case.washes),
            (MachineKind::Dryer, &case.dries),
        ] {
            assert_eq!(&SoldItem::runs(items, kind), names, "{}", case.name);
        }
        let alone = SoldItem::of_sales([sale.id]).await.unwrap();
        assert_eq!(&alone[&sale.id], items, "{}", case.name);
    }
}

/// A package of its own with `parts` of the fixture in it, each with one item.
async fn set_of(seller: &mut Seller, parts: &[Part]) -> PartSet {
    let package = CatalogueItem::factory()
        .of(ItemKind::Package)
        .recycle(&seller.shop)
        .create()
        .await
        .unwrap();
    let from_ms = now_ms();
    for (part_no, part) in (1..).zip(parts) {
        let item_id = seller.item(&part.name, part.kind, part.tracked).await;
        let stored = create!(PackagePart {
            shop_id: seller.shop.id,
            package_id: package.id,
            from_ms,
            part_no,
            quantity: part.quantity,
            name: part.choice.clone(),
            set_by: seller.owner.id,
        });
        create!(PackagePartItem {
            shop_id: seller.shop.id,
            part_id: stored.await.unwrap().id,
            item_id,
            usual: true,
        })
        .await
        .unwrap();
    }
    let mut sets = PartSet::of([package.id]).await.unwrap();
    // The newest first: a package of the factory may have a set of its own.
    sets.remove(&package.id).unwrap().swap_remove(0)
}

#[laravel::test]
async fn f018_sc008_the_parts_of_every_package_fit_only_their_own_set(_app: Application) {
    let mut seller = Seller::new().await;
    let mut packages = 0;
    for line in cases().iter().flat_map(|c| &c.lines) {
        if line.kind != ItemKind::Package {
            continue;
        }
        packages += 1;
        let set = set_of(&mut seller, &line.parts).await;
        let sold = |set: &PartSet| -> Vec<NewLinePart> {
            let part = |p: &SetPart| NewLinePart {
                item_id: p.items[0].item_id,
                quantity: p.part.quantity,
                asked: None,
                taken: Default::default(),
            };
            set.parts.iter().map(part).collect()
        };
        assert!(fits(&set, &sold(&set)), "{}", line.name);
        for changed in 0..line.parts.len() {
            let mut more = sold(&set);
            more[changed].quantity += 1;
            let mut other = sold(&set);
            other[changed].item_id = Uuid::max();
            let mut less = sold(&set);
            less.remove(changed);
            for parts in [more, other, less] {
                assert!(!fits(&set, &parts), "{}: {parts:?}", line.name);
            }
        }
    }
    assert!(packages > 0);
}
