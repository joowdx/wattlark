//! 027 data-model.md: what the database itself refuses about uses, what a package leaves out, used
//! stock, products that are Not sold, and packs.

use crate::f003_common;

use app::models::{
    CatalogueItem, ItemKind, LineSpec, Outcome, Sale, Shift, VoidDecision, VoidRequest,
};
use f003_common::ledger::refused;
use f003_common::sql::{accepted, insert, quoted};
use f003_common::{Pos, past_sale, pos, void};
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;

type Changes<'a> = &'a [(&'a str, &'a str)];

/// The shop of the kit with two products and a package, and a product of the other shop.
struct Rows {
    pos: Pos,
    ariel: Uuid,
    surf: Uuid,
    full: Uuid,
    elsewhere: Uuid,
}

async fn rows() -> Rows {
    let pos = pos().await;
    let of = async |shop, kind| {
        let item = CatalogueItem::factory().recycle(shop).of(kind);
        item.create().await.unwrap().id
    };
    Rows {
        ariel: of(&pos.shop, ItemKind::Product).await,
        surf: of(&pos.shop, ItemKind::Product).await,
        full: of(&pos.shop, ItemKind::Package).await,
        elsewhere: of(&pos.other_shop, ItemKind::Product).await,
        pos,
    }
}

impl Rows {
    fn shop(&self) -> (&'static str, String) {
        ("shop_id", quoted(self.pos.shop.id))
    }

    fn set(&self, table: &str, id: Uuid, of: (&'static str, Uuid), changes: Changes) -> String {
        let row = vec![
            ("id", quoted(id)),
            self.shop(),
            (of.0, quoted(of.1)),
            ("from_ms", "5".to_owned()),
            ("set_by", quoted(self.pos.owner.id)),
        ];
        insert(table, &row, changes)
    }

    fn uses(&self, id: Uuid, item: Uuid, changes: Changes) -> String {
        self.set("use_sets", id, ("item_id", item), changes)
    }

    fn leaves_out(&self, id: Uuid, package: Uuid, changes: Changes) -> String {
        self.set("left_out_sets", id, ("package_id", package), changes)
    }

    /// 1 of `product` in the set `of`, at place 1.
    fn used(&self, of: Uuid, product: Uuid, changes: Changes) -> String {
        let row = vec![
            ("set_id", quoted(of)),
            ("product_id", quoted(product)),
            self.shop(),
            ("amount", "1".to_owned()),
            ("place", "1".to_owned()),
            ("paused", "0".to_owned()),
        ];
        insert("use_set_items", &row, changes)
    }

    fn left_out(&self, of: Uuid, part: Uuid, product: Uuid, changes: Changes) -> String {
        let row = vec![
            ("set_id", quoted(of)),
            ("item_id", quoted(part)),
            ("product_id", quoted(product)),
            self.shop(),
        ];
        insert("left_out_items", &row, changes)
    }

    fn way(&self, item: Uuid, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            self.shop(),
            ("item_id", quoted(item)),
            ("from_ms", "5".to_owned()),
            ("sold", "'not_sold'".to_owned()),
            ("one_only", "0".to_owned()),
            ("set_by", quoted(self.pos.owner.id)),
        ];
        insert("item_ways", &row, changes)
    }

    /// An entry of 2 Ariel less that the wash of `sale` used.
    fn stock(&self, id: Uuid, sale: Uuid, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(id)),
            self.shop(),
            ("item_id", quoted(self.ariel)),
            ("type", "'used'".to_owned()),
            ("delta", "-2".to_owned()),
            ("sale_id", quoted(sale)),
            ("used_by_id", quoted(self.pos.wash.id)),
            ("used_by_name", "'Wash'".to_owned()),
            ("recorded_by", quoted(self.pos.owner.id)),
            ("ts_ms", "5".to_owned()),
            ("arrived_ms", "5".to_owned()),
        ];
        insert("stock_entries", &row, changes)
    }

    /// An entry that puts 2 Ariel back, for `decision`.
    fn back(&self, decision: Uuid, changes: Changes) -> String {
        let row = vec![
            ("id", quoted(uuid7())),
            self.shop(),
            ("item_id", quoted(self.ariel)),
            ("type", "'voided_back'".to_owned()),
            ("delta", "2".to_owned()),
            ("void_decision_id", quoted(decision)),
            ("recorded_by", quoted(self.pos.owner.id)),
            ("ts_ms", "6".to_owned()),
            ("arrived_ms", "6".to_owned()),
        ];
        insert("stock_entries", &row, changes)
    }
}

/// The approved void of `sale`.
async fn voided(pos: &Pos, sale: &Sale) -> Uuid {
    void(pos, sale, Some(Outcome::Approve)).await;
    let request = VoidRequest::query().filter(VoidRequest::sale_id.eq(sale.id));
    let request = request.first_or_fail().await.unwrap();
    let decision = VoidDecision::query().filter(VoidDecision::request_id.eq(request.id));
    decision.first_or_fail().await.unwrap().id
}

async fn in_the_same_shift(pos: &Pos, sale: &Sale) -> Sale {
    let line = LineSpec {
        item_id: pos.wash.id,
        item_name: pos.wash.name.clone(),
        item_kind: pos.wash.kind,
        quantity: 1,
        unit_price_minor: 6_000,
    };
    let shift = Shift::find_or_fail(sale.shift_id.unwrap()).await.unwrap();
    let again = Sale::factory().recycle(&pos.shop).recycle(&shift);
    let again = again.recycle(&pos.owner).lines(vec![line]);
    again.create().await.unwrap()
}

async fn cannot_be_changed_or_emptied(table: &str) {
    refused(&format!("UPDATE {table} SET shop_id = shop_id")).await;
    refused(&format!("DELETE FROM {table}")).await;
}

#[laravel::test]
async fn f027_schema_only_a_wash_a_dry_or_a_service_uses_something(_app: Application) {
    let r = rows().await;
    for item in [&r.pos.wash, &r.pos.dry, &r.pos.detergent] {
        accepted(&r.uses(uuid7(), item.id, &[])).await;
    }
    for item in [r.ariel, r.full, r.elsewhere] {
        refused(&r.uses(uuid7(), item, &[])).await;
    }
    let wash = r.pos.wash.id;
    refused(&r.uses(uuid7(), wash, &[])).await;
    accepted(&r.uses(uuid7(), wash, &[("from_ms", "6")])).await;
    for wrong in [
        ("from_ms", "NULL"),
        ("set_by", "NULL"),
        ("set_by", "'nobody'"),
        ("shop_id", &quoted(r.pos.other_shop.id)),
    ] {
        refused(&r.uses(uuid7(), wash, &[("from_ms", "7"), wrong])).await;
    }
    cannot_be_changed_or_emptied("use_sets").await;
}

#[laravel::test]
async fn f027_schema_a_set_has_each_product_once_with_an_amount(_app: Application) {
    let r = rows().await;
    let set = uuid7();
    accepted(&r.uses(set, r.pos.wash.id, &[])).await;
    for wrong in [
        ("amount", "0"),
        ("amount", "100001"),
        ("amount", "NULL"),
        ("place", "0"),
        ("paused", "2"),
        ("paused", "NULL"),
        ("shop_id", &quoted(r.pos.other_shop.id)),
        ("set_id", "'none'"),
    ] {
        refused(&r.used(set, r.ariel, &[wrong])).await;
    }
    accepted(&r.used(set, r.ariel, &[("amount", "100000")])).await;
    refused(&r.used(set, r.ariel, &[("place", "2")])).await;
    refused(&r.used(set, r.surf, &[])).await;
    accepted(&r.used(set, r.surf, &[("place", "2"), ("paused", "1")])).await;
    for item in [r.pos.dry.id, r.full, r.elsewhere] {
        refused(&r.used(set, item, &[("place", "3")])).await;
    }
    cannot_be_changed_or_emptied("use_set_items").await;
}

#[laravel::test]
async fn f027_schema_only_a_package_leaves_something_out(_app: Application) {
    let r = rows().await;
    let set = uuid7();
    accepted(&r.leaves_out(set, r.full, &[])).await;
    refused(&r.leaves_out(uuid7(), r.full, &[])).await;
    accepted(&r.leaves_out(uuid7(), r.full, &[("from_ms", "6")])).await;
    for item in [r.pos.wash.id, r.ariel, r.elsewhere] {
        refused(&r.leaves_out(uuid7(), item, &[("from_ms", "7")])).await;
    }
    refused(&r.leaves_out(uuid7(), r.full, &[("from_ms", "7"), ("set_by", "NULL")])).await;

    let wash = r.pos.wash.id;
    accepted(&r.left_out(set, wash, r.ariel, &[])).await;
    refused(&r.left_out(set, wash, r.ariel, &[])).await;
    accepted(&r.left_out(set, wash, r.surf, &[])).await;
    accepted(&r.left_out(set, r.pos.dry.id, r.ariel, &[])).await;
    refused(&r.left_out(set, wash, r.elsewhere, &[])).await;
    refused(&r.left_out(set, r.elsewhere, r.ariel, &[])).await;
    refused(&r.left_out(uuid7(), wash, r.ariel, &[])).await;
    cannot_be_changed_or_emptied("left_out_items").await;
    cannot_be_changed_or_emptied("left_out_sets").await;
}

#[laravel::test]
async fn f027_schema_a_used_entry_names_its_sale_and_who_used_it(_app: Application) {
    let r = rows().await;
    let sale = past_sale(&r.pos, &r.pos.wash, 6_000).await.id;
    for wrong in [
        ("delta", "0"),
        ("delta", "2"),
        ("sale_id", "NULL"),
        ("used_by_id", "NULL"),
        ("used_by_id", &quoted(r.elsewhere)),
        ("used_by_name", "NULL"),
        ("used_by_name", "' '"),
        ("used_by_name", &quoted("x".repeat(131))),
        ("type", "'sold'"),
        ("type", "'taken'"),
        ("item_id", &quoted(r.pos.wash.id)),
        ("submit_key", "'sixteen-letters-0'"),
    ] {
        refused(&r.stock(uuid7(), sale, &[wrong])).await;
    }
    accepted(&r.stock(uuid7(), sale, &[("used_by_name", &quoted("x".repeat(130)))])).await;
    // Once for each sale, product and item.
    refused(&r.stock(uuid7(), sale, &[])).await;
    accepted(&r.stock(uuid7(), sale, &[("item_id", &quoted(r.surf))])).await;
    accepted(&r.stock(uuid7(), sale, &[("used_by_id", &quoted(r.pos.dry.id))])).await;
    let sold = [
        ("type", "'sold'"),
        ("used_by_id", "NULL"),
        ("used_by_name", "NULL"),
    ];
    accepted(&r.stock(uuid7(), sale, &sold)).await;
    accepted(&r.stock(uuid7(), sale, &sold)).await;
    cannot_be_changed_or_emptied("stock_entries").await;
}

#[laravel::test]
async fn f027_schema_a_void_puts_back_an_entry_of_its_own_sale_once(_app: Application) {
    let r = rows().await;
    let sale = past_sale(&r.pos, &r.pos.wash, 6_000).await;
    let another = in_the_same_shift(&r.pos, &sale).await;
    let [ariel, surf, elsewhere, delivery] = std::array::from_fn(|_| uuid7());
    accepted(&r.stock(ariel, sale.id, &[])).await;
    accepted(&r.stock(surf, sale.id, &[("item_id", &quoted(r.surf))])).await;
    accepted(&r.stock(elsewhere, another.id, &[])).await;
    let came = [
        ("type", "'stock_in'"),
        ("delta", "2"),
        ("sale_id", "NULL"),
        ("used_by_id", "NULL"),
        ("used_by_name", "NULL"),
    ];
    accepted(&r.stock(delivery, sale.id, &came)).await;

    let decision = voided(&r.pos, &sale).await;
    for wrong in [surf, elsewhere, delivery, uuid7()] {
        refused(&r.back(decision, &[("puts_back_id", &quoted(wrong))])).await;
    }
    let ariel = quoted(ariel);
    refused(&r.back(decision, &[("puts_back_id", &ariel), ("delta", "1")])).await;
    refused(&r.stock(uuid7(), sale.id, &[("puts_back_id", &ariel)])).await;
    accepted(&r.back(decision, &[("puts_back_id", &ariel)])).await;
    refused(&r.back(decision, &[("puts_back_id", &ariel)])).await;
    // A void from before 027 names none.
    accepted(&r.back(decision, &[])).await;
}

#[laravel::test]
async fn f027_schema_only_a_product_is_not_sold_and_never_one_for_each_item(_app: Application) {
    let r = rows().await;
    accepted(&r.way(r.ariel, &[])).await;
    refused(&r.way(r.ariel, &[("one_only", "1")])).await;
    refused(&r.way(r.pos.detergent.id, &[])).await;
    accepted(&r.way(
        r.pos.detergent.id,
        &[("sold", "'add_on'"), ("one_only", "1")],
    ))
    .await;
    refused(&r.way(r.pos.wash.id, &[("sold", "'alone'")])).await;
    cannot_be_changed_or_emptied("item_ways").await;
}

#[laravel::test]
async fn f027_schema_a_pack_has_a_name_and_units_and_is_of_a_product(_app: Application) {
    let r = rows().await;
    let pack = |item: Uuid, name: &str, units: &str| {
        let item = quoted(item);
        format!(
            "UPDATE catalogue_items SET pack_name = {name}, pack_units = {units} WHERE id = {item}"
        )
    };
    let long = quoted("x".repeat(21));
    for (name, units) in [
        ("'jug'", "NULL"),
        ("NULL", "4000"),
        ("' '", "4000"),
        (long.as_str(), "4000"),
        ("'jug'", "1"),
        ("'jug'", "100001"),
    ] {
        refused(&pack(r.ariel, name, units)).await;
    }
    accepted(&pack(r.ariel, "'jug'", "2")).await;
    accepted(&pack(r.ariel, &quoted("x".repeat(20)), "100000")).await;
    accepted(&pack(r.ariel, "NULL", "NULL")).await;
    refused(&pack(r.pos.wash.id, "'jug'", "4000")).await;
}
