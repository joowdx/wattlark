//! 027 research R5: what a sale uses, over the examples that the tablet and the Counter share.

use crate::f003_common;

use std::collections::HashMap;

use app::models::{
    Asks, CatalogueItem, ItemKind, LeftOut, LeftOutSet, Out, SoldItem, SoldPackage, TakenWith, Use,
    UseSet, UseSetItem, Uses,
};
use app::services::uses::used;
use f003_common::pos;
use laravel::model::create;
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

struct Examples {
    ids: HashMap<String, Uuid>,
    all: Value,
}

fn examples() -> Examples {
    let all: Value = serde_json::from_str(include_str!("fixtures/uses.json")).unwrap();
    let items = list(&all["items"]);
    let ids = items.map(|item| (text(&item["id"]), uuid7())).collect();
    Examples { ids, all }
}

fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

impl Examples {
    fn id(&self, name: &Value) -> Uuid {
        self.ids[name.as_str().unwrap()]
    }

    fn uses(&self) -> HashMap<Uuid, Vec<Use>> {
        let one = |used: &Value| Use {
            product: self.id(&used["item_id"]),
            amount: used["amount"].as_i64().unwrap(),
            paused: false,
        };
        let of = |item: &Value| (self.id(&item["id"]), list(&item["uses"]).map(one).collect());
        list(&self.all["items"]).map(of).collect()
    }

    fn left_out(&self) -> HashMap<Uuid, Vec<Out>> {
        let one = |out: &Value| Out {
            part: self.id(&out["part"]),
            product: self.id(&out["item_id"]),
        };
        let of = |item: &Value| {
            let out = list(&item["left_out"]).map(one).collect();
            (self.id(&item["id"]), out)
        };
        list(&self.all["items"]).map(of).collect()
    }

    /// What `sale` sold: the parts of a package in place of it, and what was taken with a line after.
    fn sold(&self, sale: &Value) -> Vec<SoldItem> {
        let mut sold = Vec::new();
        for line in list(&sale["lines"]) {
            let times = line["quantity"].as_i64().unwrap();
            let package = SoldPackage {
                item_id: self.id(&line["item_id"]),
                name: text(&line["item_id"]),
                quantity: times,
            };
            let parts = list(&line["parts"]).map(|part| SoldItem {
                package: Some(package.clone()),
                ..self.item(part, times)
            });
            sold.extend(parts);
            if line["parts"].is_null() {
                sold.push(self.item(line, 1));
            }
            let add_ons = list(&line["add_ons"]).map(|add_on| SoldItem {
                taken_with: Some(TakenWith {
                    add_on_id: uuid7(),
                    item_id: package.item_id,
                    name: package.name.clone(),
                    piece: add_on["piece"].as_i64().unwrap(),
                    pieces: times,
                }),
                ..self.item(add_on, 1)
            });
            sold.extend(add_ons);
        }
        sold
    }

    fn item(&self, of: &Value, times: i64) -> SoldItem {
        SoldItem {
            sale_id: uuid7(),
            item_id: self.id(&of["item_id"]),
            name: text(&of["item_id"]),
            variant: None,
            kind: ItemKind::Service,
            quantity: of["quantity"].as_i64().unwrap() * times,
            amount_minor: 0,
            package: None,
            taken_with: None,
            line_id: uuid7(),
            line_no: 1,
            part_id: None,
            part_no: None,
            tracked: false,
            queue_id: None,
            asks_photo: Asks::No,
            no_photo: None,
        }
    }
}

#[test]
fn f027_what_a_sale_uses_is_as_in_the_shared_examples() {
    let examples = examples();
    let (uses, left_out) = (examples.uses(), examples.left_out());
    let mut seen = 0;
    for sale in list(&examples.all["sales"]) {
        let found = used(&examples.sold(sale), &uses, &left_out);
        let found = found.iter().map(|used| {
            let product = examples.ids.iter().find(|(_, id)| **id == used.product);
            json!({ "by": used.name, "product_id": product.unwrap().0, "units": used.units })
        });
        assert_eq!(found.collect::<Value>(), sale["used"], "{}", sale["what"]);
        seen += 1;
    }
    assert!(seen > 15);
}

#[test]
fn f027_a_paused_product_is_not_taken() {
    let examples = examples();
    let mut uses = examples.uses();
    uses.values_mut()
        .flatten()
        .for_each(|one| one.paused = true);
    for sale in list(&examples.all["sales"]) {
        assert!(used(&examples.sold(sale), &uses, &HashMap::new()).is_empty());
    }
}

#[laravel::test]
async fn f027_what_an_item_uses_is_the_last_set_begun_by_then(_app: Application) {
    let pos = pos().await;
    let product = CatalogueItem::factory()
        .recycle(&pos.shop)
        .product("sachet");
    let [ariel, surf] = [product.clone().create(), product.create()];
    let (ariel, surf) = (ariel.await.unwrap().id, surf.await.unwrap().id);
    let set = |from_ms: i64| {
        let set = UseSet::factory().recycle(&pos.shop).recycle(&pos.owner);
        set.recycle(&pos.wash)
            .state(move |set, _| set.from_ms(from_ms))
    };
    set(10).using(ariel, 1, 1).create().await.unwrap();
    let later = set(20).using(surf, 3, 1).create().await.unwrap();
    create!(UseSetItem {
        set_id: later.id,
        product_id: ariel,
        shop_id: pos.shop.id,
        amount: 2,
        place: 2,
        paused: true,
    })
    .await
    .unwrap();

    let at = async |ms| {
        let mut uses = Uses::at([pos.wash.id], ms).await.unwrap();
        let uses = uses.remove(&pos.wash.id);
        uses.map(|uses| {
            uses.taken()
                .map(|u| (u.product, u.amount))
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(at(9).await, None);
    assert_eq!(at(10).await, Some(vec![(ariel, 1)]));
    assert_eq!(at(19).await, Some(vec![(ariel, 1)]));
    assert_eq!(at(20).await, Some(vec![(surf, 3)]));

    // Who uses it, also while it is paused; not who once did.
    for product in [ariel, surf] {
        let with = Uses::with(pos.shop.id, product).await.unwrap();
        assert_eq!(with.len(), 1);
        assert_eq!(with[0].set.id, later.id);
    }
    set(30).create().await.unwrap();
    assert!(Uses::with(pos.shop.id, surf).await.unwrap().is_empty());
}

#[laravel::test]
async fn f027_what_a_package_leaves_out_is_the_last_set_begun_by_then(_app: Application) {
    let pos = pos().await;
    let item = CatalogueItem::factory().recycle(&pos.shop);
    let ariel = item.clone().product("sachet").create().await.unwrap().id;
    let full = item.of(ItemKind::Package).create().await.unwrap();
    let set = |from_ms: i64| {
        let set = LeftOutSet::factory().recycle(&pos.shop).recycle(&pos.owner);
        set.recycle(&full).state(move |set, _| set.from_ms(from_ms))
    };
    let out = Out {
        part: pos.wash.id,
        product: ariel,
    };
    set(10).without(out.part, ariel).create().await.unwrap();
    set(20).create().await.unwrap();
    let at = async |ms| {
        let mut left_out = LeftOut::at([full.id], ms).await.unwrap();
        left_out.remove(&full.id).map(|left_out| left_out.items)
    };
    assert_eq!(at(9).await, None);
    assert_eq!(at(10).await, Some(vec![out]));
    assert_eq!(at(20).await, Some(Vec::new()));
}
