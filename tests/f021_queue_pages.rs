//! 021 US4 on the owner's page: when the queue has two parts, and which orders are under Released.

mod f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::models::{Order, QueueStep, Shop};
use app::support::shop_time;
use f021_common::asking;
use f021_common::f018::f014::f010::f003::queue::Step;
use f021_common::f018::f014::*;
use f021_common::f018::{change, line};
use f021_common::shoes::{Shoes, shoes};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY: i64 = 24 * 60 * MINUTE;

async fn queue(app: &Application, f: &Shoes) -> AssertablePage {
    owner_page(app, &f.kit, "queue").await.assert_inertia()
}

fn cleaning(f: &Shoes) -> Value {
    asking(line(&f.sells.shoes, 1, 25_000, &[]), "no", "no", true)
}

fn wash(f: &Shoes) -> Value {
    line(&f.kit.pos.wash, 1, 6_000, &[])
}

/// Orders 1, 2 and on, one for each of `sales`, which are the records from 2 on.
async fn sold(app: &Application, f: &Shoes, sales: &[Vec<Value>]) {
    let records: Vec<_> = (2..)
        .zip(sales)
        .map(|(seq, lines)| {
            let mut sale = f.sale(seq, lines, None);
            sale["data"]["order_number"] = json!(seq - 1);
            sale
        })
        .collect();
    assert_eq!(outcomes(app, &records).await, vec!["stored"; sales.len()]);
}

/// Order `number` leaves the shop at `ms`, by Ben.
async fn released(f: &Shoes, number: i64, ms: i64) {
    let state = order(number).await;
    let release = Step {
        reason: Some("In a hurry"),
        ..Step::new(QueueStep::Released)
    };
    let ben = f.kit.pos.ben.id;
    release.save_by(&state.sale, &state.order, ben, ms).await;
}

fn numbers(page: &AssertablePage, prop: &str) -> Vec<i64> {
    let rows = page.prop(prop).unwrap().as_array().unwrap();
    rows.iter().map(|o| o["number"].as_i64().unwrap()).collect()
}

/// The first moment of the shop's day, and now.
async fn today(page: &AssertablePage, f: &Shoes) -> (i64, i64) {
    let now = page.prop("server_now_ms").unwrap().as_i64().unwrap();
    let shop = Shop::find_or_fail(f.kit.pos.shop.id).await.unwrap();
    let midnight = shop_time::day_start_ms(now, &shop.time_zone).unwrap();
    (midnight, now)
}

#[laravel::test]
async fn f021_as4_9_the_choice_is_there_while_a_service_is_or_was_tracked(app: Application) {
    let f = shoes(&app).await;
    sold(&app, &f, &[vec![wash(&f)]]).await;
    let has = async || queue(&app, &f).await.prop("has_services").cloned();
    assert_eq!(has().await, Some(json!(false)));

    let tracked = async |on: bool| {
        let mut changes = ItemChanges::default();
        changes.asked.tracked = Some(on);
        change(&f.kit, &f.sells.shoes, changes).await;
    };
    tracked(true).await;
    assert_eq!(has().await, Some(json!(true)));
    tracked(false).await;
    assert_eq!(has().await, Some(json!(false)));
}

/// Whether there is a choice when the only order of a service was released `days` ago.
async fn has_services_after(app: &Application, days: i64) -> bool {
    let f = shoes(app).await;
    sold(app, &f, &[vec![cleaning(&f)]]).await;
    let page = queue(app, &f).await;
    page.equals("has_services", true);
    let (_, now) = today(&page, &f).await;
    released(&f, 1, now - days * DAY).await;
    let page = queue(app, &f).await;
    page.prop("has_services").unwrap().as_bool().unwrap()
}

#[laravel::test]
async fn f021_as4_9_an_order_of_services_keeps_the_choice_for_30_days(app: Application) {
    assert!(has_services_after(&app, 29).await);
}

#[laravel::test]
async fn f021_as4_9_no_choice_is_left_after_the_30_days(app: Application) {
    assert!(!has_services_after(&app, 31).await);
}

#[laravel::test]
async fn f021_as4_10_released_today_begins_at_the_shops_midnight(app: Application) {
    let f = shoes(&app).await;
    let sales = [
        vec![wash(&f)],
        vec![cleaning(&f)],
        vec![wash(&f), cleaning(&f)],
        vec![wash(&f)],
    ];
    sold(&app, &f, &sales).await;
    let page = queue(&app, &f).await;
    page.equals("released_today", json!([]))
        .equals("orders.0.time_certain", true);
    let (midnight, _) = today(&page, &f).await;

    released(&f, 1, midnight - 1).await;
    released(&f, 2, midnight).await;
    released(&f, 3, midnight + 1).await;
    let page = queue(&app, &f).await;
    assert_eq!(
        numbers(&page, "released_today"),
        [3, 2],
        "the last one first"
    );
    assert_eq!(numbers(&page, "orders"), [4]);
    page.equals("released_today.1.released.ms", midnight)
        .equals(
            "released_today.1.released.by",
            f.kit.pos.ben.username.as_str(),
        )
        .equals("released_today.1.laundry", Value::Null)
        .equals("released_today.1.services.stage", "released");
}

#[laravel::test]
async fn f021_as4_11_the_30_days_before_are_read_when_asked(app: Application) {
    let f = shoes(&app).await;
    let sales: Vec<_> = (0..4).map(|_| vec![cleaning(&f)]).collect();
    sold(&app, &f, &sales).await;
    let page = queue(&app, &f).await;
    let (midnight, now) = today(&page, &f).await;
    released(&f, 1, now - 31 * DAY).await;
    released(&f, 2, now - 29 * DAY).await;
    released(&f, 3, midnight - 1).await;
    released(&f, 4, midnight).await;

    let page = queue(&app, &f).await;
    page.missing("released");
    let asked = page.reload_only(&["released"]).await;
    assert_eq!(numbers(&asked, "released"), [4, 3, 2]);
}

/// The page looks for a number or a name in these two lists (021 FR-033).
#[laravel::test]
async fn f021_fr033_both_parts_and_released_can_be_searched(app: Application) {
    let f = shoes(&app).await;
    let sales = [vec![wash(&f)], vec![cleaning(&f)], vec![cleaning(&f)]];
    sold(&app, &f, &sales).await;
    let page = queue(&app, &f).await;
    let (_, now) = today(&page, &f).await;
    released(&f, 3, now - DAY).await;

    let asked = queue(&app, &f)
        .await
        .reload_only(&["orders", "released"])
        .await;
    assert_eq!(numbers(&asked, "orders"), [1, 2]);
    assert_eq!(numbers(&asked, "released"), [3]);
    assert_eq!(Order::query().count().await.unwrap(), 3);
}
