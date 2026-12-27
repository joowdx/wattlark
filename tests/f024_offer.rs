//! 024 US1: the owner says what an item offers, and Prices, the app, the Counter and the change
//! history have it.

use crate::f024_common;

use app::models::{AddOns, CatalogueItem, SoldAs};
use f024_common::f021::f018::f014::Kit;
use f024_common::f021::f018::f014::f010::f003::count;
use f024_common::f021::f018::f014::f010::{kit, sign_in};
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn shop() -> (Kit, Care) {
    let kit = kit().await;
    let care = care(&kit).await;
    (kit, care)
}

async fn sets_of(item: &CatalogueItem) -> usize {
    let sets = AddOns::of([item.id]).await.unwrap();
    sets.get(&item.id).map_or(0, Vec::len)
}

#[laravel::test]
async fn f024_as1_1_a_wash_a_dry_a_service_and_a_package_have_add_ons(app: Application) {
    let (kit, care) = shop().await;
    let sent = ids(&[&care.sole, &care.laces]);
    for item in [&kit.pos.wash, &kit.pos.dry, &care.deep, &care.full] {
        assert_eq!(row(&app, &kit, &item.name).await["add_ons"], json!([]));
        let page = save(&app, &kit, item, json!({ "add_ons": sent })).await;
        assert_eq!(says(&page, "add_ons"), None);
        assert_eq!(row(&app, &kit, &item.name).await["add_ons"], sent);
    }
    // Together with a new item.
    let body = json!({ "name": "Repair", "kind": "service", "price": "90", "add_ons": sent });
    let page = add(&app, &kit, body).await;
    assert_eq!(named(&page, "items", "Repair")["add_ons"], sent);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as1_2_a_product_has_no_add_ons(app: Application) {
    let (kit, care) = shop().await;
    let page = save(
        &app,
        &kit,
        &care.laces,
        json!({ "add_ons": ids(&[&care.sole]) }),
    )
    .await;
    let no = Some("A product has no add-ons.".to_owned());
    assert_eq!(says(&page, "add_ons"), no);
    assert!(named(&page, "items", "Laces").get("add_ons").is_none());
    assert_eq!(count("add_on_sets").await, 0);
}

#[laravel::test]
async fn f024_as1_3_what_cannot_be_an_add_on_is_refused_all_at_once(app: Application) {
    let (kit, care) = shop().await;
    save(&app, &kit, &care.rush, json!({ "active": false })).await;
    sold_as(&kit, &care.shelf.downy, SoldAs::Choice).await;
    let sent = [
        &care.deep,
        &kit.pos.wash,
        &kit.pos.dry,
        &care.full,
        &care.rush,
        &care.shelf.downy,
        &care.sole,
        &care.sole,
    ];
    let page = save(&app, &kit, &care.deep, json!({ "add_ons": ids(&sent) })).await;
    let expected = [
        Some("An item cannot be its own add-on."),
        Some("Wash cannot be an add-on. Only products and services can."),
        Some("Dry cannot be an add-on. Only products and services can."),
        Some("Full cannot be an add-on. Only products and services can."),
        Some("Rush Service is retired."),
        Some("Downy is Choice only. Change that first, or pick another."),
        None,
        Some("Sole Unyellowing is already in the list."),
    ];
    for (i, message) in expected.into_iter().enumerate() {
        let said = says(&page, &format!("add_ons.{i}"));
        assert_eq!(said.as_deref(), message, "{i}");
    }
    let other = CatalogueItem::factory().service().create().await.unwrap();
    let page = save(&app, &kit, &care.deep, json!({ "add_ons": [other.id] })).await;
    let said = says(&page, "add_ons.0");
    assert_eq!(said.as_deref(), Some("Pick an item from the price list."));
    assert_eq!(count("add_on_sets").await, 0);
}

#[laravel::test]
async fn f024_as1_4_prices_the_counter_and_the_app_have_them_in_order(app: Application) {
    let (kit, care) = shop().await;
    let token = sign_in(&app, "ana").await;
    offer(&kit, &care.deep, &[&care.sole, &care.laces, &care.water]).await;
    offer(&kit, &care.premium, &[&care.sole]).await;
    let in_order = ids(&[&care.sole, &care.laces, &care.water]);
    let deep = row(&app, &kit, "Deep Cleaning").await;
    assert_eq!(deep["add_ons"], in_order);
    assert_eq!(
        (&deep["offered_by"], &deep["picked_in"]),
        (&json!([]), &json!([]))
    );
    let sole = row(&app, &kit, "Sole Unyellowing").await;
    assert_eq!(
        sole["offered_by"],
        json!(["Deep Cleaning", "Premium Cleaning"])
    );
    let ariel = row(&app, &kit, "Ariel").await;
    assert_eq!(ariel["picked_in"], json!(["Full"]));
    let in_order = offered(&[&care.sole, &care.laces, &care.water]);
    let counter = owner_page(&app, &kit, "/counter").await;
    assert_eq!(
        named(&counter, "items", "Deep Cleaning")["add_ons"],
        in_order
    );
    let of_app = in_catalogue(&app, &token, "Deep Cleaning").await;
    assert_eq!(of_app["add_ons"], in_order);
    assert!(
        in_catalogue(&app, &token, "Laces")
            .await
            .get("add_ons")
            .is_none()
    );
}

#[laravel::test]
async fn f024_as1_5_a_change_is_a_new_list_with_its_place_in_the_history(app: Application) {
    let (kit, care) = shop().await;
    let send = async |items: &[&CatalogueItem]| {
        let page = save(&app, &kit, &care.deep, json!({ "add_ons": ids(items) })).await;
        assert_eq!(says(&page, "add_ons"), None);
        history(&app, &kit).await.remove(0)
    };
    let first = send(&[&care.laces, &care.sole]).await;
    let said = |row: &Value| row["what"].as_str().unwrap().to_owned();
    assert!(
        said(&first).contains("Add-ons: added Laces, Sole Unyellowing"),
        "{first}"
    );
    let second = send(&[&care.sole, &care.rush]).await;
    assert!(
        said(&second).contains("Add-ons: added Rush Service; removed Laces"),
        "{second}"
    );
    assert!(!said(&second).contains("add_on_set"), "{second}");
    let third = send(&[&care.rush, &care.sole]).await;
    assert!(
        said(&third).contains("Add-ons: in another order"),
        "{third}"
    );
    assert_eq!(sets_of(&care.deep).await, 3);

    // The same list, also beside another change, is no new one.
    let entries = count("audit_log").await;
    send(&[&care.rush, &care.sole]).await;
    assert_eq!(
        (sets_of(&care.deep).await, count("audit_log").await),
        (3, entries)
    );
    let body = json!({ "name": "Deep Clean", "add_ons": ids(&[&care.rush, &care.sole]) });
    save(&app, &kit, &care.deep, body).await;
    assert_eq!(
        (sets_of(&care.deep).await, count("audit_log").await),
        (3, entries + 1)
    );
    let none = send(&[]).await;
    assert!(
        said(&none).contains("removed Rush Service, Sole Unyellowing"),
        "{none}"
    );
    assert_checked().await;
}

#[laravel::test]
async fn f024_as1_6_every_item_offers_it_at_its_new_price(app: Application) {
    let (kit, care) = shop().await;
    let token = sign_in(&app, "ana").await;
    offer(&kit, &care.deep, &[&care.sole]).await;
    offer(&kit, &care.premium, &[&care.sole]).await;
    reprice(&kit, &care.sole, 16_000).await;
    let sole = in_catalogue(&app, &token, "Sole Unyellowing").await;
    assert_eq!(sole["price_minor"], 16_000);
    for name in ["Deep Cleaning", "Premium Cleaning"] {
        let offered = &in_catalogue(&app, &token, name).await["add_ons"];
        assert_eq!(offered[0]["id"], sole["id"]);
    }
    assert_eq!(sets_of(&care.deep).await, 1);
}

#[laravel::test]
async fn f024_as1_7_a_retired_add_on_is_offered_by_none_until_it_is_put_back(app: Application) {
    let (kit, care) = shop().await;
    let token = sign_in(&app, "ana").await;
    offer(&kit, &care.deep, &[&care.sole, &care.water]).await;
    let named_there = row(&app, &kit, "Sole Unyellowing").await;
    assert_eq!(named_there["offered_by"], json!(["Deep Cleaning"]));
    let page = save(&app, &kit, &care.sole, json!({ "active": false })).await;
    assert_eq!(says(&page, "active"), None);
    let water = ids(&[&care.water]);
    assert_eq!(row(&app, &kit, "Deep Cleaning").await["add_ons"], water);
    assert_eq!(
        in_catalogue(&app, &token, "Deep Cleaning").await["add_ons"],
        offered(&[&care.water])
    );

    // The form sends what it showed, which is no change.
    let body = json!({ "price": "310", "add_ons": water });
    save(&app, &kit, &care.deep, body).await;
    assert_eq!(sets_of(&care.deep).await, 1);
    save(&app, &kit, &care.sole, json!({ "active": true })).await;
    let both = ids(&[&care.sole, &care.water]);
    assert_eq!(row(&app, &kit, "Deep Cleaning").await["add_ons"], both);

    // Also after the list was changed without it.
    save(&app, &kit, &care.sole, json!({ "active": false })).await;
    let body = json!({ "add_ons": ids(&[&care.water, &care.laces]) });
    save(&app, &kit, &care.deep, body).await;
    let shown = ids(&[&care.water, &care.laces]);
    assert_eq!(row(&app, &kit, "Deep Cleaning").await["add_ons"], shown);
    save(&app, &kit, &care.sole, json!({ "active": true })).await;
    let all = ids(&[&care.sole, &care.water, &care.laces]);
    assert_eq!(row(&app, &kit, "Deep Cleaning").await["add_ons"], all);
}

#[laravel::test]
async fn f024_as1_8_one_only_starts_on_for_a_service_and_off_for_a_product(app: Application) {
    let (kit, care) = shop().await;
    let token = sign_in(&app, "ana").await;
    for (item, starts) in [(&care.sole, true), (&care.laces, false)] {
        let now = async || {
            let counter = owner_page(&app, &kit, "/counter").await;
            let shown = [
                row(&app, &kit, &item.name).await["one_only"].clone(),
                named(&counter, "items", &item.name)["one_only"].clone(),
                in_catalogue(&app, &token, &item.name).await["one_only"].clone(),
            ];
            assert!(shown.iter().all(|one| *one == shown[0]), "{shown:?}");
            shown[0].clone()
        };
        assert_eq!(now().await, starts);
        // What it is already is no change.
        let rows = (count("item_ways").await, count("audit_log").await);
        save(&app, &kit, item, json!({ "one_only": starts })).await;
        assert_eq!((count("item_ways").await, count("audit_log").await), rows);
        save(&app, &kit, item, json!({ "one_only": !starts })).await;
        assert_eq!(now().await, !starts);
        let said = history(&app, &kit).await.remove(0);
        let words = if starts { "on → off" } else { "off → on" };
        let what = said["what"].as_str().unwrap();
        assert!(what.contains(&format!("One only: {words}")), "{what}");
        assert!(!what.contains("way"), "{what}");
    }
    for item in [&kit.pos.wash, &kit.pos.dry, &care.full] {
        assert!(row(&app, &kit, &item.name).await.get("one_only").is_none());
        let page = save(&app, &kit, item, json!({ "one_only": true })).await;
        let only = Some("Only a product or a service has this.".to_owned());
        assert_eq!(says(&page, "one_only"), only);
    }
    let body = json!({ "name": "Bag", "kind": "product", "unit": "piece", "price": "20", "one_only": true });
    let page = add(&app, &kit, body).await;
    assert_eq!(named(&page, "items", "Bag")["one_only"], true);
    assert_checked().await;
}
