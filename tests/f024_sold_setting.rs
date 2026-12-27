//! 024 US3: an item can be Add-on only or Choice only.

use crate::f024_common;

use app::models::{Sale, SoldAs, StockEntry};
use f024_common::f021::f018::f014::f010::f003::count;
use f024_common::f021::f018::f014::f010::{kit, refused, sign_in, stored};
use f024_common::f021::f018::{choice, f014::opening, holds, in_cash, line, package, part};
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn f024_as3_1_products_and_services_start_on_their_own(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    for item in [&care.sole, &care.laces] {
        assert_eq!(row(&app, &kit, &item.name).await["sold"], "alone");
        save(&app, &kit, item, json!({ "sold": "add_on" })).await;
        assert_eq!(row(&app, &kit, &item.name).await["sold"], "add_on");
    }
    for item in [&kit.pos.wash, &kit.pos.dry, &care.full] {
        assert!(row(&app, &kit, &item.name).await.get("sold").is_none());
        let page = save(&app, &kit, item, json!({ "sold": "add_on" })).await;
        let only = Some("Only a product or a service has this.".to_owned());
        assert_eq!(says(&page, "sold"), only);
    }
    let body = json!({ "name": "Polish", "kind": "service", "price": "20", "sold": "add_on" });
    let page = add(&app, &kit, body).await;
    assert_eq!(named(&page, "items", "Polish")["sold"], "add_on");
}

#[laravel::test]
async fn f024_as3_2_the_app_and_the_counter_know_how_each_item_is_sold(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let token = sign_in(&app, "ana").await;
    sold_as(&kit, &care.sole, SoldAs::AddOn).await;
    sold_as(&kit, &care.shelf.downy, SoldAs::Choice).await;
    let counter = owner_page(&app, &kit, "/counter").await;
    let expected = [
        ("Sole Unyellowing", json!("add_on")),
        ("Downy", json!("choice")),
        ("Laces", json!("alone")),
        ("Full", json!(null)),
    ];
    for (name, sold) in expected {
        assert_eq!(named(&counter, "items", name)["sold"], sold, "{name}");
        assert_eq!(
            in_catalogue(&app, &token, name).await["sold"],
            sold,
            "{name}"
        );
    }
}

#[laravel::test]
async fn f024_as3_3_a_sale_of_it_as_a_line_is_refused(app: Application) {
    let (kit, care, token) = selling(&app).await;
    sold_as(&kit, &care.sole, SoldAs::AddOn).await;
    sold_as(&kit, &care.shelf.downy, SoldAs::Choice).await;
    for (item, shown) in [(&care.sole, SOLE), (&care.shelf.downy, 1_200)] {
        let sale = in_cash(&[line(item, 1, shown, &[])]);
        let answer = refused(&app, &token, "sale", sale, "price_changed").await;
        let said = &answer["errors"]["lines.0.item_id"][0];
        let words = format!("{} is not sold on its own any more.", item.name);
        assert_eq!(said, &json!(words));
    }
    assert_eq!(Sale::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f024_as3_4_a_pick_cannot_be_add_on_only(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let send = async |sold: &str| {
        let page = save(&app, &kit, &care.shelf.ariel, json!({ "sold": sold })).await;
        says(&page, "sold")
    };
    let one = "It is a pick in Full. Take it out of it first.";
    assert_eq!(send("add_on").await.as_deref(), Some(one));
    let parts = vec![
        part(&care.laces, 1),
        choice("Soap", 1, &[&care.shelf.ariel, &care.shelf.tide]),
    ];
    let shoes = package(&kit, "Shoe Care", 30_000, parts).await;
    let two = "It is a pick in Full and Shoe Care. Take it out of them first.";
    assert_eq!(send("add_on").await.as_deref(), Some(two));
    assert_eq!(count("item_ways").await, 0);
    // Choice only is right for a pick.
    assert_eq!(send("choice").await, None);
    // Off the list, the packages hold it no more.
    for package in [&shoes, &care.full] {
        save(&app, &kit, package, json!({ "active": false })).await;
    }
    assert_eq!(send("add_on").await, None);
}

#[laravel::test]
async fn f024_as3_5_one_that_is_offered_cannot_be_choice_only(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    offer(&kit, &care.deep, &[&care.sole]).await;
    let send = async || {
        let page = save(&app, &kit, &care.sole, json!({ "sold": "choice" })).await;
        says(&page, "sold")
    };
    let one = "Deep Cleaning offers it as an add-on. Take it off there first.";
    assert_eq!(send().await.as_deref(), Some(one));
    offer(&kit, &care.premium, &[&care.sole]).await;
    let two = "Deep Cleaning and Premium Cleaning offer it as an add-on. Take it off there first.";
    assert_eq!(send().await.as_deref(), Some(two));
    offer(&kit, &care.deep, &[]).await;
    offer(&kit, &care.premium, &[]).await;
    assert_eq!(send().await, None);
}

#[laravel::test]
async fn f024_as3_6_prices_knows_what_nobody_can_sell(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    sold_as(&kit, &care.sole, SoldAs::AddOn).await;
    let sole = row(&app, &kit, "Sole Unyellowing").await;
    assert_eq!(
        (&sole["sold"], &sole["offered_by"]),
        (&json!("add_on"), &json!([]))
    );
    offer(&kit, &care.deep, &[&care.sole]).await;
    let sole = row(&app, &kit, "Sole Unyellowing").await;
    assert_eq!(sole["offered_by"], json!(["Deep Cleaning"]));
    sold_as(&kit, &care.shelf.downy, SoldAs::Choice).await;
    let downy = row(&app, &kit, "Downy").await;
    assert_eq!(downy["picked_in"], json!(["Full"]));
}

#[laravel::test]
async fn f024_as3_7_its_stock_is_kept_as_any_other(app: Application) {
    let (kit, care, token) = selling(&app).await;
    sold_as(&kit, &care.laces, SoldAs::AddOn).await;
    let page = owner_page(&app, &kit, "/stock").await;
    let rows = page.prop("products").or_else(|| page.prop("rows"));
    let rows = rows.unwrap().as_array().unwrap();
    assert!(
        rows.iter().any(|r| r["item"]["name"] == "Laces"),
        "{rows:?}"
    );
    let entries = [
        json!({ "submit_key": "laces-0001-0001-01", "type": "stock_in",
            "lines": [{ "item_id": care.laces.id, "quantity": 6 }] }),
        json!({ "submit_key": "laces-0001-0001-02", "type": "count",
            "lines": [{ "item_id": care.laces.id, "counted": 40 }] }),
    ];
    for entry in entries {
        stored(&app, &token, "stock", entry).await;
    }
    let on_hand = StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap();
    assert_eq!(on_hand[&care.laces.id], 40);
}

#[laravel::test]
async fn f024_as3_8_a_change_is_in_the_history_from_what_to_what(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let body = json!({ "sold": "add_on", "one_only": false });
    save(&app, &kit, &care.sole, body.clone()).await;
    let said = history(&app, &kit).await.remove(0);
    let what = said["what"].as_str().unwrap();
    assert!(what.contains("Sold: On its own → Add-on only"), "{what}");
    assert!(what.contains("One only: on → off"), "{what}");
    assert_eq!(said["who"], kit.pos.owner.username);
    let rows = (count("item_ways").await, count("audit_log").await);
    save(&app, &kit, &care.sole, body).await;
    assert_eq!((count("item_ways").await, count("audit_log").await), rows);
    assert_checked().await;
}

#[laravel::test]
async fn f024_as3_9_it_can_be_a_fixed_part_of_a_package(app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let token = sign_in(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    sold_as(&kit, &care.sole, SoldAs::AddOn).await;
    sold_as(&kit, &care.laces, SoldAs::Choice).await;
    let parts = vec![part(&care.sole, 1), part(&care.laces, 1)];
    let fresh = package(&kit, "Fresh pair", 20_000, parts).await;
    let parts = [holds(&care.sole, 1), holds(&care.laces, 1)];
    let sale = in_cash(&[line(&fresh, 1, 20_000, &parts)]);
    stored(&app, &token, "sale", sale).await;
    assert_checked().await;
}
