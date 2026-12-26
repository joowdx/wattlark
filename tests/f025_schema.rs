//! 025 data-model.md: what the database itself refuses about items with variants, their options,
//! values and variants.
//!
//! NOT YET RUN: written before 024 was ready and before the migration of 025, so never compiled.

mod f003_common;

use app::models::{CatalogueItem, ItemKind, Shop};
use f003_common::ledger::refused;
use f003_common::sql::{accepted, insert, quoted};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

/// Two shops; the first has Wire with a colour, Red, and Linen Spray with a size, 100 ml.
struct Rows {
    shop: Shop,
    other: Shop,
    wire: Uuid,
    colour: Uuid,
    red: Uuid,
    spray: Uuid,
    size: Uuid,
    small: Uuid,
}

fn family(id: Uuid, shop: &Shop, changes: &[(&str, &str)]) -> String {
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("name", quoted(id)),
        ("kind", "'product'".to_owned()),
    ];
    insert("item_families", &row, changes)
}

fn option(id: Uuid, shop: &Shop, family: Uuid, changes: &[(&str, &str)]) -> String {
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("family_id", quoted(family)),
        ("name", "'Colour'".to_owned()),
        ("place", "1".to_owned()),
    ];
    insert("item_options", &row, changes)
}

fn value(id: Uuid, shop: &Shop, option: Uuid, changes: &[(&str, &str)]) -> String {
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("option_id", quoted(option)),
        ("name", "'Red'".to_owned()),
        ("place", "1".to_owned()),
    ];
    insert("item_option_values", &row, changes)
}

fn item(id: Uuid, shop: &Shop, changes: &[(&str, &str)]) -> String {
    let row = vec![
        ("id", quoted(id)),
        ("shop_id", quoted(shop.id)),
        ("name", quoted(id)),
        ("kind", "'product'".to_owned()),
        ("unit", "'roll'".to_owned()),
        ("icon", "'bag'".to_owned()),
        ("colour", "0".to_owned()),
        ("created_ms", "5".to_owned()),
    ];
    insert("catalogue_items", &row, changes)
}

async fn rows() -> Rows {
    let shop = Shop::factory().create().await.unwrap();
    let other = Shop::factory().create().await.unwrap();
    let [wire, colour, red, spray, size, small] = std::array::from_fn(|_| uuid7());
    accepted(&family(wire, &shop, &[("name", "'Wire'")])).await;
    accepted(&option(colour, &shop, wire, &[])).await;
    accepted(&value(red, &shop, colour, &[])).await;
    accepted(&family(spray, &shop, &[("name", "'Linen Spray'")])).await;
    accepted(&option(size, &shop, spray, &[("name", "'Size'")])).await;
    accepted(&value(small, &shop, size, &[("name", "'100 ml'")])).await;
    Rows {
        shop,
        other,
        wire,
        colour,
        red,
        spray,
        size,
        small,
    }
}

impl Rows {
    /// A new variant of `family`, without its values.
    async fn variant(&self, family: Uuid) -> Uuid {
        let id = uuid7();
        accepted(&item(id, &self.shop, &[("family_id", &quoted(family))])).await;
        id
    }

    fn variant_value(&self, item: Uuid, option: Uuid, value: Uuid) -> String {
        let row = vec![
            ("item_id", quoted(item)),
            ("option_id", quoted(option)),
            ("shop_id", quoted(self.shop.id)),
            ("value_id", quoted(value)),
        ];
        insert("variant_values", &row, &[])
    }
}

/// `name` of `longest` letters is taken by `sql`, and an empty or a longer one is not.
async fn takes_names_to(longest: usize, sql: impl Fn(&str) -> String) {
    for wrong in ["", "  ", &"x".repeat(longest + 1)] {
        refused(&sql(&quoted(wrong))).await;
    }
    accepted(&sql(&quoted("x".repeat(longest)))).await;
}

#[laravel::test]
async fn f025_schema_an_item_with_variants_is_a_product_or_a_service(_app: Application) {
    let r = rows().await;
    let of = |changes: &[(&str, &str)]| family(uuid7(), &r.shop, changes);
    takes_names_to(60, |name| of(&[("name", name)])).await;
    accepted(&of(&[("kind", "'service'")])).await;
    for kind in ["'washer'", "'dryer'", "'package'", "NULL"] {
        refused(&of(&[("kind", kind)])).await;
    }
    let wire = quoted(r.wire);
    refused(&format!(
        "UPDATE item_families SET kind = 'service' WHERE id = {wire}"
    ))
    .await;
}

#[laravel::test]
async fn f025_schema_a_name_can_be_used_again_after_its_family_ended(_app: Application) {
    let r = rows().await;
    let again = [("name", "'Wire'")];
    refused(&family(uuid7(), &r.shop, &again)).await;
    accepted(&family(uuid7(), &r.other, &again)).await;
    let wire = quoted(r.wire);
    accepted(&format!(
        "UPDATE item_families SET ended_ms = 9 WHERE id = {wire}"
    ))
    .await;
    accepted(&family(uuid7(), &r.shop, &again)).await;
    refused(&family(uuid7(), &r.shop, &again)).await;
}

#[laravel::test]
async fn f025_schema_an_option_has_its_own_name_and_place(_app: Application) {
    let r = rows().await;
    let of = |changes: &[(&str, &str)]| option(uuid7(), &r.shop, r.wire, changes);
    refused(&of(&[("name", "'COLOUR'"), ("place", "2")])).await;
    refused(&of(&[("name", "'Length'")])).await;
    for place in ["0", "4", "NULL"] {
        refused(&of(&[("name", "'Length'"), ("place", place)])).await;
    }
    takes_names_to(20, |name| of(&[("name", name), ("place", "2")])).await;
    refused(&option(uuid7(), &r.other, r.wire, &[("place", "3")])).await;

    // A removed one leaves its name and its place.
    let colour = quoted(r.colour);
    accepted(&format!(
        "UPDATE item_options SET removed_ms = 9 WHERE id = {colour}"
    ))
    .await;
    accepted(&of(&[])).await;
}

#[laravel::test]
async fn f025_schema_a_value_has_its_own_name_and_place(_app: Application) {
    let r = rows().await;
    let of = |changes: &[(&str, &str)]| value(uuid7(), &r.shop, r.colour, changes);
    refused(&of(&[("name", "'RED'"), ("place", "2")])).await;
    refused(&of(&[("name", "'Black'")])).await;
    for place in ["0", "21", "NULL"] {
        refused(&of(&[("name", "'Black'"), ("place", place)])).await;
    }
    takes_names_to(20, |name| of(&[("name", name), ("place", "20")])).await;
    // The same name is free in another option.
    accepted(&value(uuid7(), &r.shop, r.size, &[("place", "2")])).await;
    refused(&value(uuid7(), &r.other, r.colour, &[("place", "3")])).await;

    let red = quoted(r.red);
    accepted(&format!(
        "UPDATE item_option_values SET removed_ms = 9 WHERE id = {red}"
    ))
    .await;
    accepted(&of(&[])).await;
}

#[laravel::test]
async fn f025_schema_a_variant_has_one_value_of_each_option_of_its_item(_app: Application) {
    let r = rows().await;
    let roll = r.variant(r.wire).await;
    refused(&r.variant_value(roll, r.size, r.small)).await;
    refused(&r.variant_value(roll, r.colour, r.small)).await;
    accepted(&r.variant_value(roll, r.colour, r.red)).await;
    refused(&r.variant_value(roll, r.colour, r.red)).await;

    let alone = uuid7();
    accepted(&item(alone, &r.shop, &[])).await;
    refused(&r.variant_value(alone, r.colour, r.red)).await;

    let bottle = r.variant(r.spray).await;
    accepted(&r.variant_value(bottle, r.size, r.small)).await;
    refused("UPDATE variant_values SET shop_id = shop_id").await;
    refused("DELETE FROM variant_values").await;
}

#[laravel::test]
async fn f025_schema_only_a_product_or_a_service_is_a_variant(_app: Application) {
    let r = rows().await;
    let (wire, elsewhere) = (quoted(r.wire), uuid7());
    accepted(&family(elsewhere, &r.other, &[])).await;
    refused(&item(
        uuid7(),
        &r.shop,
        &[("family_id", &quoted(elsewhere))],
    ))
    .await;
    let bare = [
        ("family_id", &*wire),
        ("unit", "NULL"),
        ("icon", "NULL"),
        ("colour", "NULL"),
    ];
    for kind in ["'washer'", "'dryer'"] {
        let mut wash = bare.to_vec();
        wash.push(("kind", kind));
        refused(&item(uuid7(), &r.shop, &wash)).await;
        // It is the family that is refused.
        wash.retain(|(column, _)| *column != "family_id");
        accepted(&item(uuid7(), &r.shop, &wash)).await;
    }
    let package = [
        ("kind", "'package'"),
        ("unit", "NULL"),
        ("icon", "'package'"),
    ];
    accepted(&item(uuid7(), &r.shop, &package)).await;
    let mut package = package.to_vec();
    package.push(("family_id", &wire));
    refused(&item(uuid7(), &r.shop, &package)).await;
}

#[laravel::test]
async fn f025_schema_an_item_takes_the_full_name_of_a_variant(_app: Application) {
    let r = rows().await;
    takes_names_to(130, |name| item(uuid7(), &r.shop, &[("name", name)])).await;
}

#[laravel::test]
async fn f025_schema_a_dropped_item_is_off_and_leaves_its_name(_app: Application) {
    let r = rows().await;
    let of = |changes: &[(&str, &str)]| {
        let mut changes = changes.to_vec();
        changes.push(("name", "'Laundry Bag'"));
        item(uuid7(), &r.shop, &changes)
    };
    refused(&of(&[("dropped_ms", "9")])).await;
    accepted(&of(&[("dropped_ms", "9"), ("active", "0")])).await;
    accepted(&of(&[("dropped_ms", "10"), ("active", "0")])).await;
    // A retired one keeps it.
    accepted(&of(&[("active", "0")])).await;
    refused(&of(&[])).await;
}

#[laravel::test]
async fn f025_schema_only_a_variant_is_retired_with_its_item(_app: Application) {
    let r = rows().await;
    let wire = quoted(r.wire);
    let of = |changes: &[(&str, &str)]| {
        let mut changes = changes.to_vec();
        changes.push(("retired_with_item", "1"));
        item(uuid7(), &r.shop, &changes)
    };
    refused(&of(&[("active", "0")])).await;
    refused(&of(&[("family_id", &wire)])).await;
    accepted(&of(&[("family_id", &wire), ("active", "0")])).await;
}

#[laravel::test]
async fn f025_schema_the_items_made_again_keep_what_guarded_them(_app: Application) {
    let r = rows().await;
    let wash = CatalogueItem::factory()
        .of(ItemKind::Washer)
        .recycle(&r.shop)
        .create()
        .await
        .unwrap();
    let id = quoted(wash.id);
    refused(&format!("DELETE FROM catalogue_items WHERE id = {id}")).await;
    refused(&format!(
        "UPDATE catalogue_items SET kind = 'dryer' WHERE id = {id}"
    ))
    .await;
    refused(&item(uuid7(), &r.shop, &[("unit", "NULL")])).await;
    refused(&item(uuid7(), &r.shop, &[("colour", "13")])).await;
}
