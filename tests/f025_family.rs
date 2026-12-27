//! 025: an item with variants as it is stored: its options and values in the owner's order, the names
//! of a variant, and what of it is on sale (data-model.md, research R1, R2).

use crate::f003_common;

use app::models::{
    CatalogueItem, Families, Family, ItemFamily, ItemKind, ItemOption, ItemOptionValue,
    SoldVariant, VariantValue,
};
use f003_common::pos;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::testing::prelude::*;

/// Wire in Red and Black, and in 10 m and 5 m, in that order.
struct Wire {
    family: ItemFamily,
    options: [ItemOption; 2],
    values: Vec<ItemOptionValue>,
}

async fn option(family: &ItemFamily, place: i64, name: &str) -> ItemOption {
    create!(ItemOption {
        shop_id: family.shop_id,
        family_id: family.id,
        name: name,
        place: place,
    })
    .await
    .unwrap()
}

async fn value(option: &ItemOption, place: i64, name: &str) -> ItemOptionValue {
    create!(ItemOptionValue {
        shop_id: option.shop_id,
        option_id: option.id,
        name: name,
        place: place,
    })
    .await
    .unwrap()
}

async fn wire(shop: Uuid) -> Wire {
    let family = ItemFamily::factory()
        .state(move |family, _| family.shop_id(shop).name("Wire"))
        .create()
        .await
        .unwrap();
    // Made in another order than they are shown.
    let length = option(&family, 2, "Length").await;
    let colour = option(&family, 1, "Colour").await;
    let mut values = Vec::new();
    for (option, place, name) in [
        (&colour, 2, "Black"),
        (&colour, 1, "Red"),
        (&length, 2, "5 m"),
        (&length, 1, "10 m"),
    ] {
        values.push(value(option, place, name).await);
    }
    Wire {
        family,
        options: [colour, length],
        values,
    }
}

impl Wire {
    fn value(&self, name: &str) -> &ItemOptionValue {
        self.values.iter().find(|value| value.name == name).unwrap()
    }

    async fn variant(&self, by: Uuid, colour: &str, length: &str, price: i64) -> CatalogueItem {
        let (shop, family) = (self.family.shop_id, self.family.id);
        let name = Family::full_name("Wire", [colour, length]);
        let item = CatalogueItem::factory()
            .product("roll")
            .priced(price, by)
            .state(move |item, _| item.shop_id(shop).name(&name).family_id(Some(family)));
        let item = item.create().await.unwrap();
        for (option, value) in self.options.iter().rev().zip([length, colour]) {
            create!(VariantValue {
                item_id: item.id,
                option_id: option.id,
                shop_id: shop,
                value_id: self.value(value).id,
            })
            .await
            .unwrap();
        }
        item
    }
}

fn names(values: &[ItemOptionValue]) -> Vec<&str> {
    values.iter().map(|value| value.name.as_str()).collect()
}

#[test]
fn f025_the_full_name_has_the_item_and_one_value_of_each_option() {
    let name = |values: &[&str]| Family::full_name("Wire", values.iter().copied());
    assert_eq!(name(&["Red", "10 m"]), "Wire, Red, 10 m");
    assert_eq!(name(&["Red"]), "Wire, Red");
}

#[laravel::test]
async fn f025_options_and_values_are_in_the_order_of_the_owner(_app: Application) {
    let p = pos().await;
    let wire = wire(p.shop.id).await;
    let red = wire.variant(p.owner.id, "Red", "10 m", 8_000).await;
    let families = Families::of(p.shop.id).await.unwrap();
    let family = families.family(&red).unwrap();
    let options: Vec<&str> = family
        .options
        .iter()
        .map(|o| o.option.name.as_str())
        .collect();
    assert_eq!(options, ["Colour", "Length"]);
    assert_eq!(names(&family.options[0].values), ["Red", "Black"]);
    assert_eq!(names(&family.options[1].values), ["10 m", "5 m"]);
    assert_eq!(family.item.kind, ItemKind::Product);
    let values = [wire.value("Red").id, wire.value("10 m").id];
    assert_eq!(families.values(red.id), values);
}

#[laravel::test]
async fn f025_a_variant_is_told_with_its_item_and_its_values(_app: Application) {
    let p = pos().await;
    let wire = wire(p.shop.id).await;
    let black = wire.variant(p.owner.id, "Black", "5 m", 4_500).await;
    let families = Families::of(p.shop.id).await.unwrap();
    let told = families.variant(&black).unwrap();
    let column = told.column();
    assert_eq!(
        column,
        format!(
            r#"{{"id":"{}","name":"Wire","values":[{{"option":"Colour","value":"Black"}},{{"option":"Length","value":"5 m"}}]}}"#,
            wire.family.id
        )
    );
    assert_eq!(SoldVariant::read(Some(&column)), Some(told));
    assert_eq!(SoldVariant::read(None), None);
    // An item without variants has none of it.
    assert_eq!(families.variant(&p.wash), None);
    assert!(families.family(&p.wash).is_none());
    assert!(families.values(p.wash.id).is_empty());
}

#[laravel::test]
async fn f025_among_what_is_on_sale_a_value_without_a_variant_is_left_out(_app: Application) {
    let p = pos().await;
    let wire = wire(p.shop.id).await;
    let on = [
        wire.variant(p.owner.id, "Red", "5 m", 4_500).await,
        wire.variant(p.owner.id, "Black", "5 m", 4_500).await,
    ];
    let long = wire.variant(p.owner.id, "Red", "10 m", 8_000).await;
    let all = Families::of(p.shop.id).await.unwrap();
    let families = all.among(&on);
    assert_eq!(families.len(), 1);
    assert_eq!(names(&families[0].options[0].values), ["Red", "Black"]);
    assert_eq!(names(&families[0].options[1].values), ["5 m"]);
    let families = all.among(on.iter().chain([&long]));
    assert_eq!(names(&families[0].options[1].values), ["10 m", "5 m"]);
    assert!(all.among([&p.wash]).is_empty());
}

#[laravel::test]
async fn f025_what_is_on_sale_has_the_variants_under_their_item(_app: Application) {
    let p = pos().await;
    let wire = wire(p.shop.id).await;
    for (colour, length) in [
        ("Black", "5 m"),
        ("Black", "10 m"),
        ("Red", "5 m"),
        ("Red", "10 m"),
    ] {
        wire.variant(p.owner.id, colour, length, 4_500).await;
    }
    let shop = p.shop.id;
    for name in ["Wipes", "Wire brush"] {
        let item = CatalogueItem::factory()
            .product("piece")
            .priced(1_000, p.owner.id);
        let item = item.state(move |item, _| item.shop_id(shop).name(name));
        item.create().await.unwrap();
    }
    let on_sale = CatalogueItem::on_sale(shop).await.unwrap();
    let sold: Vec<&str> = on_sale.iter().map(|(item, _)| item.name.as_str()).collect();
    let from = sold.iter().position(|name| *name == "Wipes").unwrap();
    assert_eq!(
        sold[from..from + 6],
        [
            "Wipes",
            "Wire, Red, 10 m",
            "Wire, Red, 5 m",
            "Wire, Black, 10 m",
            "Wire, Black, 5 m",
            "Wire brush",
        ]
    );
}

#[laravel::test]
async fn f025_an_item_whose_variants_ended_and_a_dropped_one_are_in_no_list(_app: Application) {
    let p = pos().await;
    let wire = wire(p.shop.id).await;
    update!(ItemFamily::query().filter(ItemFamily::id.eq(wire.family.id)) { ended_ms: Some(1) })
        .await
        .unwrap();
    let families = Families::of(p.shop.id).await.unwrap();
    assert!(families.get(wire.family.id).is_none());

    let listed = async || {
        let items = CatalogueItem::query().filter(CatalogueItem::listed(p.shop.id));
        items.count().await.unwrap()
    };
    let before = listed().await;
    update!(CatalogueItem::query().filter(CatalogueItem::id.eq(p.wash.id)) {
        active: false,
        dropped_ms: Some(1),
    })
    .await
    .unwrap();
    assert_eq!(listed().await, before - 1);
}
