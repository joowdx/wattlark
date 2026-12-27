//! 025 US5: a package, a choice and an add-on name a variant, never the item as a whole.

use crate::f025_common;

use app::models::{CatalogueItem, SoldAs};
use f025_common::f018::f014::f010::{api_get, refused, stored};
use f025_common::f018::{choice, holds, in_cash, line, package, part, sets};
use f025_common::f024::f021::asking;
use f025_common::f024::{DEEP, offer, row, says, taken, with_add_ons};
use f025_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const NOT_LISTED: &str = "Pick an item from the price list.";

/// Prices after the owner adds `Wash and Fresh` with `parts`.
async fn add(app: &Application, kit: &Kit, parts: Value) -> AssertablePage {
    let list = kit.pos.path("/prices");
    let body =
        json!({ "name": "Wash and Fresh", "kind": "package", "price": "150", "parts": parts });
    let answer = app.post(&list).acting_as(&kit.pos.owner).from(&list);
    let answer = answer.json(&body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

fn fixed(item: &CatalogueItem) -> Value {
    json!({ "name": null, "quantity": 1, "items": [item.id], "usual": item.id })
}

#[laravel::test]
async fn f025_as5_1_the_owner_picks_variants_and_never_the_item(app: Application) {
    let (kit, plain, _) = Box::pin(self::plain(&app)).await;
    // Never used, so its row is dropped when it gets variants.
    let glue = product(&app, &kit, "Glue", 5_000, 0).await;
    let sizes = [option("Size", &["Small", "Large"])];
    let rows = [on(&[1], 6_000), on(&[2], 9_000)];
    let body = variants(&sizes, &rows, &[]);
    assert_saved(&put(&app, &kit, &glue, body).await);
    let small = item(&kit, "Glue, Small").await;
    let large = item(&kit, "Glue, Large").await;

    let wash = fixed(&kit.pos.wash);
    let page = add(&app, &kit, json!([wash, fixed(&glue)])).await;
    assert_eq!(says(&page, "parts.1").as_deref(), Some(NOT_LISTED));
    let picks = json!({
        "name": "Glue", "quantity": 1, "items": [small.id, large.id], "usual": small.id,
    });
    let page = add(&app, &kit, json!([wash, fixed(&large), picks])).await;
    assert_saved(&page);
    let fresh = item(&kit, "Wash and Fresh").await;
    let set = sets(&fresh).await.pop().unwrap();
    assert!(set.contains(&(large.id, 1)) && set.contains(&(small.id, 1)));

    // The same for add-ons.
    let deep = &plain.care.deep;
    let of = async |item: &CatalogueItem| {
        let body = json!({ "add_ons": [item.id] });
        let answer = app.patch(format!("/items/{}", deep.id));
        let answer = answer.acting_as(&kit.pos.owner);
        let answer = answer.from(&kit.pos.path("/prices")).json(&body);
        let answer = answer.header("accept", "text/html").follow_redirects();
        answer.await.assert_inertia()
    };
    assert!(says(&of(&glue).await, "add_ons.0").is_some());
    assert_saved(&of(&large).await);
    let shown = row(&app, &kit, "Deep Cleaning").await;
    assert_eq!(shown["add_ons"], json!([large.id]));
}

#[laravel::test]
async fn f025_as5_2_a_pick_is_a_variant_at_the_price_of_the_package(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let parts = vec![
        part(&kit.pos.wash, 1),
        choice("Spray", 1, &[&small, &large]),
    ];
    let fresh = package(&kit, "Wash and Fresh", 15_000, parts).await;
    for (pick, left) in [(&small, [7, 3]), (&large, [7, 2])] {
        let held = [holds(&kit.pos.wash, 1), holds(pick, 1)];
        let sold = in_cash(&[line(&fresh, 1, 15_000, &held)]);
        let answer = stored(&app, &token, "sale", sold).await;
        let units = [on_hand(&kit, &small).await, on_hand(&kit, &large).await];
        assert_eq!(units, left);
        assert_eq!(
            answer["on_hand"][pick.id.to_string()],
            json!(units[usize::from(pick.id == large.id)])
        );
        let shift = api_get(&app, "/shifts/current", &token).await.json();
        let sale = &shift["sales"][0];
        assert_eq!(sale["total_minor"], 15_000);
        assert_eq!(sale["lines"][0]["parts"][1]["item_name"], json!(pick.name));
    }
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as5_3_a_variant_as_an_add_on_costs_its_own_price(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let deep = &plain.care.deep;
    offer(&kit, deep, &[&large]).await;
    let with = |add_on: Value| {
        let deep = asking(line(deep, 1, DEEP, &[]), "optional", "no", true);
        in_cash(&[with_add_ons(deep, &[add_on])])
    };
    // The other size is not offered.
    let other = with(taken(1, &small, 1, SMALL));
    refused(&app, &token, "sale", other, "price_changed").await;
    assert_eq!(on_hand(&kit, &small).await, 8);

    stored(&app, &token, "sale", with(taken(1, &large, 2, LARGE))).await;
    assert_eq!(f003::last_sale().await.total_minor, DEEP + 2 * LARGE);
    let units = [on_hand(&kit, &small).await, on_hand(&kit, &large).await];
    assert_eq!(units, [8, 1]);
    f024::assert_checked().await;
}

/// The app leaves out what `sold` says; the server gives it to every variant.
#[laravel::test]
async fn f025_as5_5_add_on_only_is_of_every_variant(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let names = ["Linen Spray, 100 ml", "Linen Spray, 200 ml"];
    for (sold, said) in [(SoldAs::AddOn, "add_on"), (SoldAs::Choice, "choice")] {
        let small = item(&kit, names[0]).await;
        let mut body = as_now(&kit, &small).await;
        body["sold"] = json!(said);
        assert_saved(&put(&app, &kit, &small, body).await);
        let list = api_get(&app, "/catalogue", &token).await.json();
        let items = list["items"].as_array().unwrap();
        for name in names {
            let item = items.iter().find(|i| i["name"] == name).unwrap();
            assert_eq!(item["sold"], json!(sold), "{name}");
        }
    }
}
