//! 016 US3: the owner changes the picture of an item already on the list, and nothing else about
//! the item or its past sales changes with it.

use crate::f003_common;
use crate::f016_common;

use app::models::{CatalogueItem, ItemPrice};
use app::support::{now_ms, shop_time};
use f003_common::{Pos, count, past_sale, pos};
use f016_common::{Fx, form, fx, with};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A shop with the service "Folding", in teal with the plain stars.
async fn folding(app: &Application) -> (Fx, CatalogueItem) {
    let fx = fx().await;
    let plain = [("icon", "stars"), ("colour", "12")];
    fx.add(app, with(form("Folding", "service"), &plain)).await;
    let item = fx.item("Folding").await;
    (fx, item)
}

fn picture(of: &Value) -> (&Value, &Value) {
    (&of["icon"], &of["colour"])
}

/// The owner of `p` through the shared helpers of 016.
fn owner_of(p: &Pos) -> Fx {
    Fx {
        owner: p.owner.clone(),
        shop: p.shop.clone(),
    }
}

#[laravel::test]
async fn f016_as3_1_the_form_gets_the_present_choice(app: Application) {
    let (fx, item) = folding(&app).await;
    let row = fx.row(&app, "Folding").await;
    assert_eq!(picture(&row), (&json!("stars"), &json!(12)));
    fx.change(&app, item.id, &[("icon", "folded"), ("colour", "0")])
        .await;
    let row = fx.row(&app, "Folding").await;
    assert_eq!(picture(&row), (&json!("folded"), &json!(0)));
}

#[laravel::test]
async fn f016_as3_2_every_page_shows_the_new_picture(app: Application) {
    let p = pos().await;
    let fx = owner_of(&p);
    let sale = past_sale(&p, &p.detergent, 1_500).await;
    fx.change(&app, p.detergent.id, &[("icon", "folded"), ("colour", "0")])
        .await;
    let new = (&json!("folded"), &json!(0));
    assert_eq!(picture(&fx.row(&app, "Detergent").await), new);

    let counter = fx.page(&app, &p.counter()).await;
    let items = counter.prop("items").unwrap().as_array().unwrap();
    let tile = items.iter().find(|i| i["name"] == "Detergent").unwrap();
    assert_eq!(picture(tile), new);
    let totals = fx.page(&app, &p.path("/items")).await;
    assert_eq!(picture(&totals.prop("rows").unwrap()[0]), new);
    let shift = format!("/shifts/{}", sale.shift_id.unwrap());
    let shift = fx.page(&app, &shift).await;
    assert_eq!(picture(&shift.prop("sales").unwrap()[0]["lines"][0]), new);
}

#[laravel::test]
async fn f016_as3_3_past_sales_change_only_their_picture(app: Application) {
    let p = pos().await;
    let fx = owner_of(&p);
    let sale = past_sale(&p, &p.detergent, 1_200).await;
    let path = format!("/shifts/{}", sale.shift_id.unwrap());
    let sales = async || {
        let page = fx.page(&app, &path).await;
        page.prop("sales").unwrap().clone()
    };
    let mut expected = sales().await;
    fx.change(&app, p.detergent.id, &[("icon", "iron"), ("colour", "7")])
        .await;
    expected[0]["lines"][0]["icon"] = json!("iron");
    expected[0]["lines"][0]["colour"] = json!(7);
    assert_eq!(sales().await, expected);
}

#[laravel::test]
async fn f016_as3_4_no_new_price_and_the_history_says_from_what_to_what(app: Application) {
    let (fx, item) = folding(&app).await;
    let (prices, entries) = (count("item_prices").await, count("audit_log").await);
    // The form sends the name and price it holds too.
    let sent = [
        ("name", "Folding"),
        ("price", "15.00"),
        ("icon", "folded"),
        ("colour", "0"),
    ];
    fx.change(&app, item.id, &sent).await;
    assert_eq!(count("item_prices").await, prices);
    assert_eq!(count("audit_log").await, entries + 1);

    let page = fx.page(&app, "/system").await;
    let newest = &page.prop("history").unwrap()[0];
    let what = newest["what"].as_str().unwrap();
    let change = " changed — color: Teal to Violet; icon: Stars to Folded clothes";
    assert!(what.ends_with(change), "{what}");
    assert_eq!(newest["who"], fx.owner.username.as_str());
    let today = shop_time::local_text(now_ms(), &fx.shop.time_zone).unwrap();
    let when = newest["ts_ms"].as_i64().unwrap();
    let when = shop_time::local_text(when, &fx.shop.time_zone).unwrap();
    assert_eq!(when[..10], today[..10]);

    // One of the two alone.
    fx.change(&app, item.id, &[("icon", "folded"), ("colour", "1")])
        .await;
    let what = fx.history(&app).await.remove(0);
    assert!(what.ends_with(" — color: Violet to Pink"), "{what}");
}

#[laravel::test]
async fn f016_as3_4_saving_without_a_change_writes_nothing(app: Application) {
    let (fx, item) = folding(&app).await;
    let entries = count("audit_log").await;
    fx.change(&app, item.id, &[("icon", "stars"), ("colour", "12")])
        .await;
    assert_eq!(count("audit_log").await, entries);
}

#[laravel::test]
async fn f016_as3_5_another_name_or_price_leaves_the_picture(app: Application) {
    let (fx, item) = folding(&app).await;
    fx.change(&app, item.id, &[("icon", "folded"), ("colour", "0")])
        .await;
    fx.change(&app, item.id, &[("name", "Fold"), ("price", "20.00")])
        .await;
    let row = fx.row(&app, "Fold").await;
    assert_eq!(picture(&row), (&json!("folded"), &json!(0)));
    assert_eq!(row["price"]["minor"], 2_000);
    let said = fx.history(&app).await;
    assert!(said[..2].iter().all(|s| !s.contains("icon")), "{said:?}");
    let prices = ItemPrice::query().filter(ItemPrice::item_id.eq(item.id));
    assert_eq!(prices.get().await.unwrap().len(), 2);
}

#[laravel::test]
async fn f016_as3_6_a_retired_item_can_change(app: Application) {
    let (fx, item) = folding(&app).await;
    fx.change(&app, item.id, &[("active", "false")]).await;
    fx.change(&app, item.id, &[("icon", "hanger"), ("colour", "4")])
        .await;
    let row = fx.row(&app, "Folding").await;
    assert_eq!(picture(&row), (&json!("hanger"), &json!(4)));
    assert_eq!(row["active"], false);
}

#[laravel::test]
async fn f016_fr006_a_change_outside_the_items_set_is_refused(app: Application) {
    let p = pos().await;
    let fx = owner_of(&p);
    let entries = count("audit_log").await;
    for (item, field, value, message) in [
        (&p.detergent, "icon", "soap", "This icon is for products."),
        (
            &p.detergent,
            "icon",
            "rocket",
            "Choose one of the icons shown.",
        ),
        (
            &p.detergent,
            "colour",
            "13",
            "Choose one of the colors shown.",
        ),
        (
            &p.wash,
            "icon",
            "stars",
            "A washer or dryer item has the machine's picture.",
        ),
    ] {
        fx.change(&app, item.id, &[("name", "Other"), (field, value)])
            .await
            .assert_inertia()
            .equals(&format!("errors.{field}"), message);
        let stored = CatalogueItem::find_or_fail(item.id).await.unwrap();
        assert_eq!(
            (stored.name, stored.icon, stored.colour),
            (item.name.clone(), item.icon.clone(), item.colour),
            "{value}"
        );
    }
    assert_eq!(count("audit_log").await, entries);
}

#[laravel::test]
async fn f016_fr016_only_the_owner_changes_a_picture(app: Application) {
    let p = pos().await;
    let entries = count("audit_log").await;
    let path = format!("/items/{}", p.detergent.id);
    let choice = [("icon", "shoe"), ("colour", "1")];
    app.patch(&path)
        .acting_as(&p.ana)
        .form(choice)
        .await
        .assert_status(403);
    app.patch(&path)
        .form(choice)
        .await
        .assert_redirect_to("/login");
    assert_eq!(count("audit_log").await, entries);
}
