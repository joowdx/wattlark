//! 024: how items are sold, what they offer and what was taken with a sale are in the change history,
//! and a row changed, taken away or added past the app is found (constitution V).

use crate::f024_common;

use app::models::{AddOns, AuditEntry, ChainStatus, ItemWays, SaleAddOn, StockEntry, StockType};
use f024_common::additions::*;
use f024_common::f018::f014::Kit;
use f024_common::f018::f014::f010::f003::ledger::run;
use f024_common::f018::f014::f010::f003::{last_entry, last_sale};
use f024_common::f018::f014::f010::stored;
use f024_common::f018::{fulls, in_cash, line};
use f024_common::f021::asking;
use f024_common::*;
use laravel::str::{Uuid, uuid7};
use laravel::testing::prelude::*;
use serde_json::json;

async fn verdict() -> ChainStatus {
    app::services::AuditGate::new(true).verify().await.unwrap()
}

/// What the check finds is an entry of `entity`.
async fn assert_broken(entity: Uuid, why: &str) {
    let ChainStatus::Broken { first_bad_id } = verdict().await else {
        panic!("{why} was not found");
    };
    let entry = AuditEntry::find(first_bad_id).await.unwrap().unwrap();
    assert_eq!(entry.entity_id, entity, "{why}");
}

/// Changes each column of the row `id` of `table` and puts it back. The entry of `entity` tells it.
async fn each_change_is_found(table: &str, id: Uuid, entity: Uuid, changes: &[(&str, &str)]) {
    run(&format!("DROP TRIGGER IF EXISTS {table}_no_update"))
        .await
        .unwrap();
    for (column, value) in changes {
        let why = format!("{table}.{column}");
        run("DROP TABLE IF EXISTS kept").await.unwrap();
        let keep =
            format!("CREATE TABLE kept AS SELECT {column} AS was FROM {table} WHERE id = '{id}'");
        run(&keep).await.unwrap();
        let set = |to: &str| format!("UPDATE {table} SET {column} = {to} WHERE id = '{id}'");
        assert_eq!(run(&set(value)).await.unwrap(), 1, "{why}");
        assert_broken(entity, &why).await;
        run(&set("(SELECT was FROM kept)")).await.unwrap();
        let now = verdict().await;
        assert!(matches!(now, ChainStatus::Intact { .. }), "{why}: {now:?}");
    }
    run("DROP TABLE IF EXISTS kept").await.unwrap();
}

/// Two Deep Cleanings: Laces with the first, Laces and Rush Service with the second.
async fn sold(app: &Application) -> (Kit, Care, Uuid) {
    let (kit, care, token) = Box::pin(selling(app)).await;
    let add_ons = [
        taken(1, &care.laces, 1, LACES),
        taken(2, &care.laces, 2, LACES),
        taken(2, &care.rush, 1, RUSH),
    ];
    let lines = [with_add_ons(line(&care.deep, 2, DEEP, &[]), &add_ons)];
    stored(app, &token, "sale", in_cash(&lines)).await;
    let sale = last_sale().await.id;
    (kit, care, sale)
}

#[laravel::test]
async fn f024_fr019_the_history_names_what_was_taken_with_a_sale(app: Application) {
    let (kit, care, sale) = sold(&app).await;
    let entry = last_entry(sale).await.data_json();
    let add_ons = entry["lines"][0]["add_ons"].as_array().unwrap();
    assert_eq!(add_ons.len(), 3);
    assert_eq!(add_ons[1]["piece"], 2);
    assert_eq!(add_ons[1]["item_id"], json!(care.laces.id));
    assert_eq!(add_ons[1]["quantity"], 2);
    let history = json!(history(&app, &kit).await).to_string();
    let said = "2 × Deep Cleaning with 3 × Laces and Rush Service";
    assert!(history.contains(said), "{history}");
    assert_checked().await;
}

#[laravel::test]
async fn f024_fr019_a_sale_without_add_ons_has_no_word_of_them(app: Application) {
    let (kit, _, token) = Box::pin(selling(&app)).await;
    let lines = [line(&kit.pos.wash, 1, 6_000, &[])];
    stored(&app, &token, "sale", in_cash(&lines)).await;
    let entry = last_entry(last_sale().await.id).await.data_json();
    assert_eq!(entry["lines"][0].get("add_ons"), None);
}

#[laravel::test]
async fn f024_fr019_a_changed_add_on_of_a_sale_is_found(app: Application) {
    let (_, care, sale) = sold(&app).await;
    let rows = SaleAddOn::of([sale]).await.unwrap();
    let laces = rows.iter().find(|a| a.quantity == 2).unwrap();
    let water = format!("'{}'", care.water.id);
    let changes = [
        ("piece", "7"),
        ("item_id", water.as_str()),
        ("item_name", "'Gold laces'"),
        ("item_kind", "'service'"),
        ("place", "8"),
        ("quantity", "3"),
        ("unit_price_minor", "1"),
    ];
    // Another place or item reads as a row that the entry does not have.
    let (moved, changed) = changes.split_at(2);
    each_change_is_found("sale_add_ons", laces.id, sale, changed).await;
    for (column, value) in moved {
        let of = laces.id;
        run(&format!(
            "CREATE TABLE kept AS SELECT {column} AS was FROM sale_add_ons WHERE id = '{of}'"
        ))
        .await
        .unwrap();
        run(&format!(
            "UPDATE sale_add_ons SET {column} = {value} WHERE id = '{of}'"
        ))
        .await
        .unwrap();
        let entity = "sale_add_ons";
        assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id: of });
        run(&format!(
            "UPDATE sale_add_ons SET {column} = (SELECT was FROM kept) WHERE id = '{of}'"
        ))
        .await
        .unwrap();
        run("DROP TABLE kept").await.unwrap();
    }
    let rush = rows.iter().find(|a| a.item_id == care.rush.id).unwrap();
    let asks = [("tracked", "1"), ("asks_photo", "'optional'")];
    each_change_is_found("sale_add_ons", rush.id, sale, &asks).await;
}

#[laravel::test]
async fn f024_fr019_an_add_on_taken_away_or_added_past_the_app_is_found(app: Application) {
    let (_, care, sale) = sold(&app).await;
    let id = uuid7();
    let added = format!(
        "INSERT INTO sale_add_ons (id, shop_id, sale_id, sale_line_id, piece, place, item_id,
             item_name, item_kind, quantity, unit_price_minor, tracked, asks_photo)
         SELECT '{id}', shop_id, sale_id, sale_line_id, 1, 9, item_id, item_name, item_kind, 1, 1,
             tracked, asks_photo
         FROM sale_add_ons WHERE item_id = '{}'",
        care.rush.id
    );
    assert_eq!(run(&added).await.unwrap(), 1);
    let entity = "sale_add_ons";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });

    run("DROP TRIGGER sale_add_ons_no_delete").await.unwrap();
    let away = format!(
        "DELETE FROM sale_add_ons WHERE item_id = '{}'",
        care.rush.id
    );
    assert_eq!(run(&away).await.unwrap(), 2);
    assert_broken(sale, "an add-on taken away").await;
}

#[laravel::test]
async fn f024_fr016_the_add_on_of_a_stock_entry_is_checked(app: Application) {
    let (_, care, sale) = sold(&app).await;
    let entries = StockEntry::query()
        .filter(StockEntry::sale_id.eq(sale))
        .filter(StockEntry::r#type.eq(StockType::Sold));
    let entries = entries.get().await.unwrap();
    assert_eq!(entries.len(), 2);
    let rows = SaleAddOn::of([sale]).await.unwrap();
    let rush = rows.iter().find(|a| a.item_id == care.rush.id).unwrap();
    let rush = format!("'{}'", rush.id);
    for value in ["NULL", rush.as_str()] {
        let entry = entries[0].id;
        run("DROP TRIGGER IF EXISTS stock_entries_no_update")
            .await
            .unwrap();
        run(&format!(
            "UPDATE stock_entries SET sale_add_on_id = {value} WHERE id = '{entry}'"
        ))
        .await
        .unwrap();
        assert_broken(sale, "stock_entries.sale_add_on_id").await;
    }
}

#[laravel::test]
async fn f024_fr005_how_an_item_was_sold_is_checked(app: Application) {
    let (kit, care, _) = Box::pin(selling(&app)).await;
    one_only(&kit, &care.laces, true).await;
    let ways = ItemWays::of([care.laces.id]).await.unwrap();
    let way = ways.latest(care.laces.id).unwrap().id;
    let other = format!("'{}'", kit.pos.ana.id);
    let changes = [
        ("from_ms", "1"),
        ("sold", "'add_on'"),
        ("one_only", "0"),
        ("set_by", other.as_str()),
    ];
    each_change_is_found("item_ways", way, care.laces.id, &changes).await;
    run("DROP TRIGGER item_ways_no_delete").await.unwrap();
    run("DELETE FROM item_ways").await.unwrap();
    assert_broken(care.laces.id, "a way taken away").await;
}

#[laravel::test]
async fn f024_fr005_what_an_item_offers_is_checked(app: Application) {
    let (kit, care, _) = Box::pin(selling(&app)).await;
    let set = AddOns::present([care.deep.id]).await.unwrap()[&care.deep.id]
        .set
        .id;
    let other = format!("'{}'", kit.pos.ana.id);
    let changes = [("from_ms", "1"), ("set_by", other.as_str())];
    each_change_is_found("add_on_sets", set, care.deep.id, &changes).await;

    let set_items = "add_on_set_items";
    for kind in ["update", "delete"] {
        run(&format!("DROP TRIGGER {set_items}_no_{kind}"))
            .await
            .unwrap();
    }
    let of =
        |change: &str, place: i64| format!("{change} WHERE set_id = '{set}' AND place = {place}");
    let swap = |to: Uuid| of(&format!("UPDATE {set_items} SET add_on_id = '{to}'"), 1);
    run(&swap(care.shelf.surf.id)).await.unwrap();
    assert_broken(care.deep.id, "add_on_set_items.add_on_id").await;
    run(&swap(care.water.id)).await.unwrap();
    let now = verdict().await;
    assert!(matches!(now, ChainStatus::Intact { .. }), "{now:?}");

    run(&of(&format!("UPDATE {set_items} SET place = 9"), 1))
        .await
        .unwrap();
    assert_broken(care.deep.id, "add_on_set_items.place").await;
    run(&of(&format!("DELETE FROM {set_items}"), 9))
        .await
        .unwrap();
    assert_broken(care.deep.id, "an add-on taken out of a set").await;
}

/// The add-ons of a package are said after what is in it.
#[laravel::test]
async fn f024_fr019_a_package_with_an_add_on_reads_well(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let full = fulls(&kit, &care.full, 1, [&care.shelf.ariel, &care.shelf.downy]);
    let lines = [with_add_ons(full, &[taken(1, &care.rush, 1, RUSH)])];
    stored(&app, &token, "sale", in_cash(&lines)).await;
    let history = json!(history(&app, &kit).await).to_string();
    assert!(history.contains(") with Rush Service"), "{history}");
}

/// What the change history says of `sale`.
async fn told(app: &Application, kit: &Kit, sale: Uuid) -> String {
    let entry = last_entry(sale).await;
    let rows = history(app, kit).await;
    let row = rows.iter().find(|row| row["id"] == json!(entry.id));
    row.unwrap()["what"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn f024_fr019_what_was_added_to_an_order_is_in_the_history(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    offer(&kit, &care.premium, &[&care.rush]).await;
    let one = asking(line(&care.premium, 1, 49_900, &[]), "no", "no", true);
    let order = sold_later(&app, &token, &[pairs(&care), one]).await;
    let sole = adds(&app, &token, &order, &[taken(1, &care.sole, 1, SOLE)]).await;
    let said = told(&app, &kit, sole.id).await;
    let number = order.number;
    let words = format!("Added to order {number}: Sole Unyellowing with Deep Cleaning 1, ₱150.00");
    assert!(said.contains(&words), "{said}");
    assert!(!said.contains("order:"), "{said}");

    let mut two = adding(&order, &[taken(2, &care.laces, 3, LACES)]);
    let rush = to_line(2, taken(1, &care.rush, 1, RUSH));
    two["add_ons"].as_array_mut().unwrap().push(rush);
    stored(&app, &token, "sale", two).await;
    let said = told(&app, &kit, last_sale().await.id).await;
    let words = format!(
        "Added to order {number}: 3 × Laces with Deep Cleaning 2 and Rush Service with Premium \
         Cleaning, ₱340.00"
    );
    assert!(said.contains(&words), "{said}");
}
