//! 030 US1: the owner deletes an item that no sale has. It leaves every list, what offers it and
//! what uses it; what was sold can only be retired.

use crate::f027_common;

use app::models::{AuditEntry, CatalogueItem, PhoneRecord};
use f027_common::f018::f014::f010::f003::last_entry;
use f027_common::f025::f024::{self, taken, with_add_ons};
use f027_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;

const SOLD: &str = "was sold in the meantime, so it cannot be deleted. Retire it instead.";

/// Prices after the owner deletes `item`.
async fn delete(app: &Application, s: &Store, item: &CatalogueItem) -> AssertablePage {
    let answer = app
        .delete(format!("/items/{}", item.id))
        .acting_as(&s.kit.pos.owner)
        .from(&s.kit.pos.path("/prices"));
    answer.follow_redirects().await.assert_inertia()
}

async fn listed(app: &Application, s: &Store, path: &str, name: &str) -> bool {
    let page = f024::owner_page(app, &s.kit, path).await;
    let props = page.prop("items").or(page.prop("rows"));
    let rows = props.expect(path).as_array().unwrap();
    rows.iter()
        .any(|row| row["name"] == name || row["item"]["name"] == name)
}

/// Prices offers deleting `item`, and it works.
async fn assert_deleted(app: &Application, s: &Store, item: &CatalogueItem, name: &str) {
    assert_eq!(s.on_prices(app, item).await["never_sold"], true, "{name}");
    let page = delete(app, s, item).await;
    page.flash("success", format!("{name} deleted."))
        .missing("errors._code");
    assert!(!listed(app, s, "/prices", name).await, "{name}");
    assert_eq!(s.in_catalogue(app, item).await, Value::Null, "{name}");
}

/// Prices offers no deleting of `item`, and the server refuses it to a page that still does.
async fn assert_kept(app: &Application, s: &Store, item: &CatalogueItem, name: &str) {
    assert_eq!(s.on_prices(app, item).await["never_sold"], false, "{name}");
    delete(app, s, item)
        .await
        .equals("errors._code", "item_sold")
        .equals("errors.item", format!("{name} {SOLD}"));
    let kept = CatalogueItem::find(item.id).await.unwrap().unwrap();
    assert!(kept.active && kept.dropped_ms.is_none(), "{name}");
}

#[laravel::test]
async fn f030_as1_1_an_item_of_each_kind_is_gone_from_every_list(app: Application) {
    let s = store(&app).await;
    let full = s.full().await;
    assert_deleted(&app, &s, &full, "Full").await;
    for (item, name) in [
        (s.wash(), "Wash"),
        (&s.kit.pos.dry, "Dry"),
        (&s.shoes, "Shoe Cleaning"),
        (&s.surf, "Surf"),
    ] {
        assert_deleted(&app, &s, item, name).await;
        assert!(!listed(&app, &s, "/counter", name).await, "{name}");
    }
    assert!(!listed(&app, &s, "/stock", "Surf").await);
    assert!(listed(&app, &s, "/stock", "Ariel").await);
}

#[laravel::test]
async fn f030_as1_1_a_retired_item_is_deleted_too(app: Application) {
    let s = store(&app).await;
    s.saved(&app, &s.shoes, json!({ "active": false })).await;
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
}

#[laravel::test]
async fn f030_sc002_what_was_sold_alone_or_voided_is_kept_and_the_rest_goes(app: Application) {
    let s = store(&app).await;
    s.sells(&app, &[s.ariel_alone(1)]).await;
    assert_kept(&app, &s, &s.ariel, "Ariel").await;
    let sale = s.sells(&app, &[line(&s.surf, 1, 1_000, &[])]).await;
    s.void(&app, &sale, "approve").await;
    assert_kept(&app, &s, &s.surf, "Surf").await;
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
}

#[laravel::test]
async fn f030_as1_3_what_was_sold_in_a_package_is_kept(app: Application) {
    let s = store(&app).await;
    let full = s.full().await;
    s.sells(&app, &[s.fulls(&full, 1, &s.ariel)]).await;
    for (item, name) in [
        (&full, "Full"),
        (s.wash(), "Wash"),
        (&s.kit.pos.dry, "Dry"),
        (&s.ariel, "Ariel"),
    ] {
        assert_kept(&app, &s, item, name).await;
    }
    // The other choice was never taken, and is still in the package.
    assert_eq!(s.on_prices(&app, &s.surf).await["never_sold"], true);
}

#[laravel::test]
async fn f030_as1_3_what_was_sold_as_an_add_on_or_used_is_kept(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    f024::offer(&s.kit, s.wash(), &[&s.surf]).await;
    let wash = with_add_ons(s.a_wash(1), &[taken(1, &s.surf, 1, 1_000)]);
    s.sells(&app, &[wash]).await;
    assert_kept(&app, &s, &s.surf, "Surf").await;
    assert_kept(&app, &s, &s.ariel, "Ariel").await;
}

#[laravel::test]
async fn f030_as1_4_an_item_goes_with_all_its_variants(app: Application) {
    let s = store(&app).await;
    let types = s.with_types(&app).await;
    let page = delete(&app, &s, &types[1]).await;
    page.flash("success", "Shoe Cleaning deleted.");
    for variant in &types {
        assert_eq!(s.in_catalogue(&app, variant).await, Value::Null);
        assert!(!listed(&app, &s, "/prices", &variant.name).await);
    }
    let page = f024::owner_page(&app, &s.kit, "/prices").await;
    assert_eq!(page.prop("families").unwrap(), &json!([]));
}

#[laravel::test]
async fn f030_as1_4_one_sold_variant_keeps_them_all(app: Application) {
    let s = store(&app).await;
    let types = s.with_types(&app).await;
    s.sells(&app, &[line(&types[2], 1, 40_000, &[])]).await;
    for variant in &types {
        let row = s.on_prices(&app, variant).await;
        assert_eq!(row["never_sold"], false, "{}", variant.name);
    }
    delete(&app, &s, &types[0])
        .await
        .equals("errors.item", format!("Shoe Cleaning {SOLD}"));
    assert!(listed(&app, &s, "/prices", &types[0].name).await);
}

#[laravel::test]
async fn f030_as1_5_an_item_in_a_package_is_refused_by_its_name(app: Application) {
    let s = store(&app).await;
    let full = s.full().await;
    delete(&app, &s, &s.surf)
        .await
        .equals("errors._code", "in_package")
        .equals("errors.item", "Surf is in Full. Change that package first.");
    // A retired one can be put back, with everything that is in it.
    s.saved(&app, &full, json!({ "active": false })).await;
    delete(&app, &s, &s.surf)
        .await
        .equals("errors.item", "Surf is in Full. Change that package first.");
    delete(&app, &s, &full).await;
    assert_deleted(&app, &s, &s.surf, "Surf").await;
}

#[laravel::test]
async fn f030_as1_6_nothing_offers_or_uses_it_any_more(app: Application) {
    let s = store(&app).await;
    f024::offer(&s.kit, &s.shoes, &[&s.surf, &s.repellent]).await;
    let both = json!({ "uses": [uses(&s.surf, 2), uses(&s.ariel, 1)] });
    s.saved(&app, s.wash(), both).await;
    s.saved(&app, &s.shoes, json!({ "active": false })).await;
    let row = s.on_prices(&app, &s.surf).await;
    assert_eq!(row["goes_from"], json!(["Shoe Cleaning", "Wash"]));

    assert_deleted(&app, &s, &s.surf, "Surf").await;
    let shoes = s.on_prices(&app, &s.shoes).await;
    assert_eq!(shoes["add_ons"], json!([s.repellent.id]));
    let wash = s.on_prices(&app, s.wash()).await;
    let used = wash["uses"].as_array().unwrap();
    assert_eq!(used.len(), 1);
    assert_eq!(used[0]["item_id"], json!(s.ariel.id));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f030_as1_7_a_sale_since_the_page_was_opened_counts(app: Application) {
    let s = store(&app).await;
    assert_eq!(s.on_prices(&app, &s.ariel).await["never_sold"], true);
    s.sells(&app, &[s.ariel_alone(1)]).await;
    assert_kept(&app, &s, &s.ariel, "Ariel").await;
}

#[laravel::test]
async fn f030_as1_8_the_name_is_free_for_a_new_item(app: Application) {
    let s = store(&app).await;
    s.stock(&app, "stock_in", &s.surf, 6).await;
    let entries = count("stock_entries").await;
    assert_deleted(&app, &s, &s.surf, "Surf").await;
    // What came in stays in the past of the old one.
    assert_eq!(count("stock_entries").await, entries);
    let body = json!({ "name": "Surf", "kind": "product", "unit": "sachet", "price": "12" });
    let new = added(&app, &s.kit, body).await;
    assert_ne!(new.id, s.surf.id);
    assert_eq!(on_hand(&new).await, 0);
}

#[laravel::test]
async fn f030_as1_9_the_history_says_who_deleted_what(app: Application) {
    let s = store(&app).await;
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
    let entry: AuditEntry = last_entry(s.shoes.id).await;
    assert_eq!(entry.action, "delete");
    assert_eq!(entry.actor_user_id, Some(s.kit.pos.owner.id));
    let page = app.get("/system").acting_as(&s.kit.pos.owner).await;
    let page = page.assert_ok().assert_inertia();
    let rows = page.prop("history").unwrap().to_string();
    assert!(rows.contains("deleted — name: Shoe Cleaning"), "{rows}");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f030_as1_10_an_attendant_cannot_delete(app: Application) {
    let s = store(&app).await;
    let answer = app
        .delete(format!("/items/{}", s.shoes.id))
        .acting_as(&s.kit.pos.ana)
        .await;
    assert!(!answer.status().is_success());
    let path = format!("/items/{}", s.shoes.id);
    app.delete(path).await.assert_redirect();
    assert!(listed(&app, &s, "/prices", "Shoe Cleaning").await);
}

#[laravel::test]
async fn f030_fr002_a_sale_that_waits_for_the_owner_counts(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    // A price that they never had.
    let sale = s.waited(2, 10, &[line(&s.surf, 1, 777, &[])]);
    assert_eq!(outcomes(&app, &[sale]).await, ["unknown_price"]);
    let sale = s.waited(3, 11, &[line(s.wash(), 1, 777, &[])]);
    assert_eq!(outcomes(&app, &[sale]).await, ["unknown_price"]);
    assert_kept(&app, &s, &s.surf, "Surf").await;
    assert_kept(&app, &s, s.wash(), "Wash").await;
    assert_kept(&app, &s, &s.ariel, "Ariel").await;
}

#[laravel::test]
async fn f030_fr003_a_second_delete_is_told_that_it_is_gone(app: Application) {
    let s = store(&app).await;
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
    delete(&app, &s, &s.shoes)
        .await
        .equals("errors._code", "gone")
        .equals("errors.item", "Shoe Cleaning is no longer on the list.");
}

#[laravel::test]
async fn f030_fr009_a_sale_made_offline_with_a_deleted_item_waits_for_the_owner(app: Application) {
    let s = store(&app).await;
    let sale = s.waited(2, 10, &[line(&s.shoes, 1, 20_000, &[])]);
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
    assert_eq!(outcomes(&app, &[sale]).await, ["unknown_parts"]);
    let page = f024::owner_page(&app, &s.kit, "/held").await;
    page.equals("open.0.wrong_parts.item", "Shoe Cleaning")
        .equals("open.0.wrong_parts.why", "deleted")
        .equals("open.0.content.lines.0.name", "Shoe Cleaning");

    let record = PhoneRecord::query().filter(PhoneRecord::held_reason.is_not_null());
    let record = record.first_or_fail().await.unwrap();
    app.post(format!("/held/{}/decision", record.id))
        .acting_as(&s.kit.pos.owner)
        .from(&s.kit.pos.path("/held"))
        .form([("outcome", "accept"), ("reason", "Asked ana")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Accepted. It counts from now on.");
    assert_eq!(count("sales").await, 1);
    assert!(!listed(&app, &s, "/prices", "Shoe Cleaning").await);
}

#[laravel::test]
async fn f030_fr007_a_sale_with_a_deleted_item_names_it(app: Application) {
    let s = store(&app).await;
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
    let mut sale = s.sale(&[line(&s.shoes, 1, 20_000, &[])]);
    sale["order_number"] = Value::Null;
    let answer = f018::f014::f010::record(&app, &s.ana.token, "sale", sale).await;
    let said = answer.json().to_string();
    assert!(said.contains("Shoe Cleaning"), "{said}");
    assert!(!said.contains("variants"), "{said}");
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f030_fr011_no_other_row_changes(app: Application) {
    let s = store(&app).await;
    s.sells(&app, &[s.ariel_alone(2)]).await;
    let others = format!(
        "SELECT json_group_array(json_array(id, name, active, dropped_ms) ORDER BY id)
         FROM catalogue_items WHERE id <> '{}'",
        s.shoes.id
    );
    let stock = "SELECT json_group_array(json_array(id, delta) ORDER BY id) FROM stock_entries";
    let before = (one(&others).await, one(stock).await);
    assert_deleted(&app, &s, &s.shoes, "Shoe Cleaning").await;
    assert_eq!((one(&others).await, one(stock).await), before);
}
