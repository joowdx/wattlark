//! 018 US1: what is in a package is in the change history, and a set changed or taken away past the
//! app is found (constitution V).

use crate::f018_common;

use app::actions::catalogue_items::ItemChanges;
use app::models::{
    AuditAction, AuditEntity, CatalogueItem, ChainStatus, ItemKind, PackagePart, PackagePartItem,
    PartSet, SaleLinePart,
};
use app::services::sales_ledger::part_set_data;
use f018_common::f014::f010::f003::ledger::{audit_catalogue, audit_stock, record, run};
use f018_common::f014::f010::f003::{last_entry, pos};
use f018_common::f014::f010::{kit, sign_in, stored};
use f018_common::f014::{Kit, assert_history_agrees, hour, opening};
use f018_common::*;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn present(package: &CatalogueItem) -> PartSet {
    let mut sets = PartSet::present([package.id]).await.unwrap();
    sets.remove(&package.id).unwrap()
}

async fn verdict() -> ChainStatus {
    app::services::AuditGate::new(true).verify().await.unwrap()
}

async fn system(app: &Application, kit: &Kit) -> TestResponse {
    app.get("/system").acting_as(&kit.pos.owner).await
}

/// The kit, with an entry in the history for what its factories made.
async fn written(app: &Application) -> Kit {
    let (kit, ..) = hour(app).await;
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    kit
}

/// `Standard` with a wash, a dry and then folding too.
async fn changed(kit: &Kit) -> CatalogueItem {
    let (shelf, standard) = (shelf(kit).await, standard(kit).await);
    let more = vec![
        part(&kit.pos.wash, 1),
        part(&kit.pos.dry, 1),
        part(&shelf.folding, 1),
    ];
    let more = ItemChanges {
        parts: Some(more),
        ..ItemChanges::default()
    };
    change(kit, &standard, more).await;
    standard
}

#[laravel::test]
async fn f018_fr025_the_history_says_what_is_in_a_package(app: Application) {
    let kit = written(&app).await;
    let standard = standard(&kit).await;
    let newest = async || {
        let page = system(&app, &kit).await.assert_inertia();
        let history = page.prop("history").unwrap().clone();
        history[0]["what"].as_str().unwrap().to_owned()
    };
    let what = newest().await;
    let first = " contents changed — what is in it: 1 × Wash, 1 × Dry";
    assert!(what.ends_with(first), "{what}");

    let two = ItemChanges {
        parts: Some(vec![part(&kit.pos.wash, 2)]),
        ..ItemChanges::default()
    };
    change(&kit, &standard, two).await;
    let what = newest().await;
    let then = " contents changed — what is in it: 1 × Wash, 1 × Dry to 2 × Wash";
    assert!(what.ends_with(then), "{what}");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f018_fr025_a_part_changed_past_the_app_is_found(app: Application) {
    let kit = written(&app).await;
    let standard = changed(&kit).await;
    assert_history_agrees().await;
    run("DROP TRIGGER package_parts_no_update").await.unwrap();
    let part = present(&standard).await.parts[2].part.id;
    let more = format!("UPDATE package_parts SET quantity = 9 WHERE id = '{part}'");
    assert_eq!(run(&more).await.unwrap(), 1);
    let first_bad_id = last_entry(standard.id).await.id;
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}

#[laravel::test]
async fn f018_fr025_a_set_taken_away_past_the_app_is_found(app: Application) {
    let kit = written(&app).await;
    let standard = changed(&kit).await;
    let from_ms = present(&standard).await.from_ms();
    for table in ["package_part_items", "package_parts"] {
        run(&format!("DROP TRIGGER {table}_no_delete"))
            .await
            .unwrap();
    }
    let set = format!("SELECT id FROM package_parts WHERE from_ms = {from_ms}");
    let items = format!("DELETE FROM package_part_items WHERE part_id IN ({set})");
    assert_eq!(run(&items).await.unwrap(), 3);
    let parts = format!("DELETE FROM package_parts WHERE from_ms = {from_ms}");
    assert_eq!(run(&parts).await.unwrap(), 3);
    let first_bad_id = last_entry(standard.id).await.id;
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}

#[laravel::test]
async fn f018_fr025_a_set_without_its_entry_is_found(app: Application) {
    let kit = written(&app).await;
    let standard = standard(&kit).await;
    let copy =
        "INSERT INTO package_parts (id, shop_id, package_id, from_ms, part_no, quantity, set_by)
         SELECT 'x' || substr(id, 2), shop_id, package_id, from_ms + 9, part_no, 5, set_by
         FROM package_parts LIMIT 1";
    let copy = copy.replace(
        "'x' || substr(id, 2)",
        &format!("'{}'", laravel::str::uuid7()),
    );
    assert_eq!(run(&copy).await.unwrap(), 1);
    let id = present(&standard).await.parts[0].part.id;
    let entity = "package_parts";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });
}

/// A rebuild writes one entry for each thing it brought (017); a set and a price of the same item
/// are told apart.
#[laravel::test]
async fn f018_fr025_a_set_that_a_rebuild_brought_agrees(_app: Application) {
    let p = pos().await;
    let package = CatalogueItem::factory()
        .recycle(&p.shop)
        .of(ItemKind::Package)
        .priced(13_000, p.owner.id)
        .create()
        .await
        .unwrap();
    audit_catalogue(&p.owner, &p.shop).await;
    let part = create!(PackagePart {
        shop_id: p.shop.id,
        package_id: package.id,
        from_ms: 5,
        part_no: 1,
        quantity: 2,
        name: None,
        set_by: p.owner.id,
    });
    let part = part.await.unwrap();
    let of_part = create!(PackagePartItem {
        shop_id: p.shop.id,
        part_id: part.id,
        item_id: p.wash.id,
        usual: true,
    });
    of_part.await.unwrap();
    let entity = "package_parts";
    let id = part.id;
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });

    let data = part_set_data(&present(&package).await);
    let act = AuditAction::CarryOver;
    record(&p.owner, &p.shop, AuditEntity::Item, package.id, act, data).await;
    let now = verdict().await;
    assert!(matches!(now, ChainStatus::Intact { .. }), "{now:?}");
}

/// A sale of Standard, 130, with its wash and its dry.
async fn sold(app: &Application) -> (Kit, Uuid) {
    let kit = kit().await;
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    audit_stock(&kit.pos.owner, &kit.pos.shop).await;
    let standard = standard(&kit).await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    let sale = in_cash(&[standards(&kit, &standard, 1)]);
    let sale = stored(app, &token, "sale", sale).await;
    (kit, sale["id"].as_str().unwrap().parse().unwrap())
}

#[laravel::test]
async fn f018_fr025_the_history_says_what_was_in_a_package_sold(app: Application) {
    let (kit, _) = sold(&app).await;
    let page = system(&app, &kit).await.assert_inertia();
    let history = page.prop("history").unwrap().as_array().unwrap().clone();
    let said = |words: &str| {
        history
            .iter()
            .any(|h| h["what"].to_string().contains(words))
    };
    assert!(said("1 × Standard (Wash, Dry)"), "{history:?}");
    let now = verdict().await;
    assert!(matches!(now, ChainStatus::Intact { .. }), "{now:?}");
}

#[laravel::test]
async fn f018_fr025_a_part_of_a_sale_that_was_changed_is_found(app: Application) {
    let (_, sale) = sold(&app).await;
    run("DROP TRIGGER sale_line_parts_no_update").await.unwrap();
    for change in [
        "quantity = 2",
        "unit_price_minor = 1",
        "item_name = 'Hot wash'",
        "choice_name = 'Wash'",
    ] {
        let (column, _) = change.split_once(' ').unwrap();
        let before = SaleLinePart::query().first().await.unwrap().unwrap();
        let set = format!(
            "UPDATE sale_line_parts SET {change} WHERE id = '{}'",
            before.id
        );
        assert_eq!(run(&set).await.unwrap(), 1);
        let first_bad_id = last_entry(sale).await.id;
        assert_eq!(
            verdict().await,
            ChainStatus::Broken { first_bad_id },
            "{change}"
        );
        let back = match column {
            "quantity" => "quantity = 1".to_owned(),
            "unit_price_minor" => format!("unit_price_minor = {}", before.unit_price_minor),
            "item_name" => format!("item_name = '{}'", before.item_name),
            _ => "choice_name = NULL".to_owned(),
        };
        let set = format!(
            "UPDATE sale_line_parts SET {back} WHERE id = '{}'",
            before.id
        );
        run(&set).await.unwrap();
        let now = verdict().await;
        assert!(matches!(now, ChainStatus::Intact { .. }), "{now:?}");
    }
}

#[laravel::test]
async fn f018_fr025_a_part_of_a_sale_that_was_taken_away_or_added_is_found(app: Application) {
    let (_, sale) = sold(&app).await;
    let id = laravel::str::uuid7();
    let added = format!(
        "INSERT INTO sale_line_parts (id, shop_id, sale_line_id, part_no, item_id, item_name,
             item_kind, quantity, unit_price_minor)
         SELECT '{id}', shop_id, sale_line_id, 9, item_id, item_name, item_kind, 1, 1
         FROM sale_line_parts LIMIT 1"
    );
    assert_eq!(run(&added).await.unwrap(), 1);
    let entity = "sale_line_parts";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });

    run("DROP TRIGGER sale_line_parts_no_delete").await.unwrap();
    run("DELETE FROM sale_line_parts WHERE part_no IN (2, 9)")
        .await
        .unwrap();
    let first_bad_id = last_entry(sale).await.id;
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}
