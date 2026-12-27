//! 027: what items use and what of it was taken is in the change history, and a row changed or taken
//! away past the app is found (constitution V).

use crate::f027_common;

use app::models::{AuditEntry, ChainStatus, UseSet};
use f027_common::f018::f014::f010::f003::ledger::run;
use f027_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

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

/// Changes each column of the row of `table` that `row` finds, and puts it back. The entry of
/// `entity` tells it.
async fn each_change_is_found(table: &str, row: &str, entity: Uuid, changes: &[(&str, &str)]) {
    run(&format!("DROP TRIGGER IF EXISTS {table}_no_update"))
        .await
        .unwrap();
    let of = one(&format!(
        "SELECT CAST(rowid AS TEXT) FROM {table} WHERE {row}"
    ))
    .await;
    for (column, value) in changes {
        let why = format!("{table}.{column}");
        run("DROP TABLE IF EXISTS kept").await.unwrap();
        let keep =
            format!("CREATE TABLE kept AS SELECT {column} AS was FROM {table} WHERE rowid = {of}");
        run(&keep).await.unwrap();
        let set = |to: &str| format!("UPDATE {table} SET {column} = {to} WHERE rowid = {of}");
        assert_eq!(run(&set(value)).await.unwrap(), 1, "{why}");
        assert_broken(entity, &why).await;
        run(&set("(SELECT was FROM kept)")).await.unwrap();
        let now = verdict().await;
        assert!(matches!(now, ChainStatus::Intact { .. }), "{why}: {now:?}");
    }
    run("DROP TABLE IF EXISTS kept").await.unwrap();
}

#[laravel::test]
async fn f027_a_changed_use_is_found(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let wash = s.wash().id;
    let set = UseSet::query().first_or_fail().await.unwrap().id;
    let ana = format!("'{}'", s.ana.user);
    let sets = [("from_ms", "1"), ("set_by", ana.as_str())];
    each_change_is_found("use_sets", &format!("id = '{set}'"), wash, &sets).await;
    let surf = format!("'{}'", s.surf.id);
    let items = [
        ("product_id", surf.as_str()),
        ("amount", "2"),
        ("paused", "1"),
    ];
    each_change_is_found("use_set_items", &format!("set_id = '{set}'"), wash, &items).await;
}

#[laravel::test]
async fn f027_a_use_of_another_item_or_taken_away_is_found(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    run("DROP TRIGGER use_set_items_no_delete").await.unwrap();
    run("DELETE FROM use_set_items").await.unwrap();
    assert_broken(s.wash().id, "a product that is not used any more").await;

    run("DROP TRIGGER use_sets_no_update").await.unwrap();
    let dry = s.kit.pos.dry.id;
    run(&format!("UPDATE use_sets SET item_id = '{dry}'"))
        .await
        .unwrap();
    let id = UseSet::query().first_or_fail().await.unwrap().id;
    let entity = "use_sets";
    assert_eq!(verdict().await, ChainStatus::Unrecorded { entity, id });
}

#[laravel::test]
async fn f027_the_history_says_what_changed_in_what_is_used(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let steps = [
        (
            s.wash(),
            json!({ "uses": [uses(&s.ariel, 1), uses(&s.cleaner, 1_250)] }),
        ),
        (
            s.wash(),
            json!({ "uses": [uses(&s.cleaner, 1_250), uses(&s.ariel, 1)] }),
        ),
        (s.wash(), json!({ "uses": [uses(&s.ariel, 2)] })),
        (&s.ariel, json!({ "active": false })),
        (&s.ariel, json!({ "active": true })),
    ];
    for (item, body) in steps {
        s.saved(&app, item, body).await;
    }
    let page = app.get("/system").acting_as(&s.kit.pos.owner).await;
    let page = page.assert_inertia();
    let history = page.prop("history").unwrap().to_string();
    for said in [
        "Uses: added Ariel, 1 sachet",
        "Uses: added Shoe Cleaner, 1,250 ml",
        "Uses: in another order",
        "Uses: Ariel 1 sachet → 2 sachet; removed Shoe Cleaner",
        "Uses: no Ariel while it is retired",
        "Uses: Ariel again, 2 sachet",
    ] {
        assert!(history.contains(said), "{said} in {history}");
    }
}

#[laravel::test]
async fn f027_the_history_says_what_is_left_out_and_what_it_comes_in(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let full = s.full().await;
    let without = json!([left_out(s.wash(), &s.ariel)]);
    let steps = [
        (&full, json!({ "left_out": without })),
        (&full, json!({ "left_out": [] })),
        (
            &s.cleaner,
            json!({ "pack": { "name": "jug", "units": 4_000 } }),
        ),
        (&s.cleaner, json!({ "pack": null })),
    ];
    for (item, body) in steps {
        s.saved(&app, item, body).await;
    }
    let page = app.get("/system").acting_as(&s.kit.pos.owner).await;
    let page = page.assert_inertia();
    let history = page.prop("history").unwrap().to_string();
    for said in [
        "— Full: leaves out Ariel of Wash\"",
        "— Full: no longer leaves out Ariel of Wash\"",
        "— Comes in: jug of 4,000 ml\"",
        "— No longer comes in: jug of 4,000 ml\"",
    ] {
        assert!(history.contains(said), "{said} in {history}");
    }
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_a_changed_used_or_put_back_entry_is_found(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(2)]).await;
    let sold = sale["id"].as_str().unwrap().parse().unwrap();
    let dry = format!("'{}'", s.kit.pos.dry.id);
    let surf = format!("'{}'", s.surf.id);
    let changes = [
        ("item_id", surf.as_str()),
        ("delta", "-1"),
        ("used_by_id", dry.as_str()),
        ("used_by_name", "'Dry'"),
    ];
    each_change_is_found("stock_entries", "type = 'used'", sold, &changes).await;

    s.void(&app, &sale, "approve").await;
    let decision = one("SELECT id FROM void_decisions").await.parse().unwrap();
    let back = "type = 'voided_back'";
    let changes = [("puts_back_id", "NULL"), ("delta", "1")];
    each_change_is_found("stock_entries", back, decision, &changes).await;
}
