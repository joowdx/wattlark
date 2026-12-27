//! 018 US5: what each item sold, with a package as one thing or by what was in it.

use crate::f018_common;

use app::models::CatalogueItem;
use f018_common::f014::f010::{kit, sign_in, stored};
use f018_common::f014::{Kit, opening};
use f018_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The kit with Ana's shift open.
async fn counter(app: &Application) -> (Kit, Shelf, String) {
    let kit = kit().await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    let shelf = shelf(&kit).await;
    (kit, shelf, token)
}

/// Full with Ariel, Full with Surf to be paid later, and a wash and two Ariel alone.
async fn sold(app: &Application) -> (Kit, Shelf) {
    let (kit, shelf, token) = counter(app).await;
    let full = full(&kit, &shelf).await;
    let paid = [
        fulls(&kit, &full, 1, [&shelf.ariel, &shelf.downy]),
        line(&kit.pos.wash, 1, 6_000, &[]),
        line(&shelf.ariel, 2, 1_500, &[]),
    ];
    stored(app, &token, "sale", in_cash(&paid)).await;
    let mut later = in_cash(&[fulls(&kit, &full, 1, [&shelf.surf, &shelf.downy])]);
    later["payment"] = json!("later");
    later["name"] = json!("Mrs. Reyes");
    stored(app, &token, "sale", later).await;
    (kit, shelf)
}

struct Shown {
    rows: Vec<Value>,
    total: i64,
    unpaid: i64,
}

async fn shown(app: &Application, kit: &Kit, view: &str) -> Shown {
    let url = kit.pos.path(&format!("/items{view}"));
    let page = app.get(url).acting_as(&kit.pos.owner).await;
    let page = page.assert_inertia();
    let minor = |prop: &str| page.prop(prop).unwrap()["minor"].as_i64().unwrap();
    Shown {
        rows: page.prop("rows").unwrap().as_array().unwrap().clone(),
        total: minor("total"),
        unpaid: minor("unpaid"),
    }
}

/// How many of `item` in `rows`, and for how much.
fn of(rows: &[Value], item: &CatalogueItem) -> Option<(i64, i64)> {
    let row = rows.iter().find(|r| r["item_id"] == json!(item.id))?;
    let amount = row["amount"]["minor"].as_i64()?;
    Some((row["quantity"].as_i64()?, amount))
}

fn package_row(rows: &[Value]) -> &Value {
    rows.iter().find(|r| r["kind"] == "package").unwrap()
}

#[laravel::test]
async fn f018_as5_1_a_package_has_its_own_row_as_sold(app: Application) {
    let (kit, shelf) = sold(&app).await;
    let shown = shown(&app, &kit, "").await;
    let full = package_row(&shown.rows);
    assert_eq!(
        (&full["name"], &full["quantity"]),
        (&json!("Full"), &json!(2))
    );
    assert_eq!(full["amount"]["minor"], 36_000);
    assert_eq!(full["unpaid"]["minor"], 18_000);
    assert_eq!(of(&shown.rows, &kit.pos.wash), Some((1, 6_000)));
    assert_eq!(of(&shown.rows, &shelf.ariel), Some((2, 3_000)));
    assert_eq!(of(&shown.rows, &shelf.downy), None, "none was sold alone");
}

#[laravel::test]
async fn f018_as5_2_the_items_of_a_package_have_shares(app: Application) {
    let (kit, shelf) = sold(&app).await;
    let shown = shown(&app, &kit, "").await;
    let items = package_row(&shown.rows)["items"].as_array().unwrap();
    assert_eq!(items.len(), 5, "each pick is apart: {items:?}");
    assert_eq!(of(items, &kit.pos.wash).unwrap().0, 2);
    assert_eq!(of(items, &shelf.ariel).unwrap().0, 1);
    assert_eq!(of(items, &shelf.surf).unwrap().0, 1);
    assert_eq!(of(items, &shelf.downy).unwrap().0, 2);
    let shares: i64 = items
        .iter()
        .map(|i| i["amount"]["minor"].as_i64().unwrap())
        .sum();
    assert_eq!(shares, 36_000);
}

#[laravel::test]
async fn f018_as5_3_by_item_has_no_package(app: Application) {
    let (kit, shelf) = sold(&app).await;
    let by_item = shown(&app, &kit, "?view=items").await;
    assert!(by_item.rows.iter().all(|r| r["kind"] != "package"));
    assert!(by_item.rows.iter().all(|r| r.get("items").is_none()));
    let sold = shown(&app, &kit, "").await;
    let items = package_row(&sold.rows)["items"].as_array().unwrap();
    for item in [&kit.pos.wash, &shelf.ariel] {
        let (alone, inside) = (of(&sold.rows, item).unwrap(), of(items, item).unwrap());
        let both = (alone.0 + inside.0, alone.1 + inside.1);
        assert_eq!(of(&by_item.rows, item), Some(both), "{}", item.name);
    }
    assert_eq!(of(&by_item.rows, &shelf.downy).unwrap().0, 2);
}

#[laravel::test]
async fn f018_as5_4_both_views_have_the_same_total(app: Application) {
    let (kit, _) = sold(&app).await;
    let sold = shown(&app, &kit, "").await;
    let by_item = shown(&app, &kit, "?view=items").await;
    assert_eq!((sold.total, sold.unpaid), (45_000, 18_000));
    assert_eq!((by_item.total, by_item.unpaid), (45_000, 18_000));
}

#[laravel::test]
async fn f018_as5_5_shares_follow_the_items_own_prices(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    // 60 + 50 + 2 × 30 + 2 × 15 = 200 alone.
    let items = [
        (&kit.pos.wash, 1),
        (&kit.pos.dry, 1),
        (&shelf.folding, 2),
        (&shelf.ariel, 2),
    ];
    let parts = items.map(|(item, quantity)| part(item, quantity)).to_vec();
    let big = package(&kit, "Big", 18_000, parts).await;
    let sold = items.map(|(item, quantity)| holds(item, quantity));
    stored(
        &app,
        &token,
        "sale",
        in_cash(&[line(&big, 1, 18_000, &sold)]),
    )
    .await;

    let rows = shown(&app, &kit, "?view=items").await.rows;
    let shares = items.map(|(item, _)| of(&rows, item).unwrap());
    assert_eq!(shares, [(1, 5_400), (1, 4_500), (2, 5_400), (2, 2_700)]);
}

#[laravel::test]
async fn f018_as5_5_a_centavo_left_over_goes_to_the_first(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let parts = vec![part(&shelf.folding, 1), part(&shelf.ariel, 2)];
    let odd = package(&kit, "Odd", 5_001, parts).await;
    let sold = [holds(&shelf.folding, 1), holds(&shelf.ariel, 2)];
    stored(
        &app,
        &token,
        "sale",
        in_cash(&[line(&odd, 1, 5_001, &sold)]),
    )
    .await;

    let rows = shown(&app, &kit, "?view=items").await.rows;
    assert_eq!(of(&rows, &shelf.folding), Some((1, 2_501)));
    assert_eq!(of(&rows, &shelf.ariel), Some((2, 2_500)));
}
