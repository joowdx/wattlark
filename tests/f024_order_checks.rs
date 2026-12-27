//! 024 US8: what came late for an order is with what the owner should look at, and a payment of a
//! whole order is one there.

use crate::f024_common;

use app::models::{Order, Sale};
use f024_common::f018::f014::f010::f003::last_sale;
use f024_common::f018::f014::f013::{SECOND_TOKEN, outcomes_from};
use f024_common::f018::f014::{MINUTE, key, opening, outcomes};
use f024_common::late::*;
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The order of record 2, stored.
async fn first(app: &Application, o: &Offline) -> (Order, Sale) {
    assert_eq!(outcomes(app, &[o.sale(2)]).await, ["stored"]);
    let sale = last_sale().await;
    (Order::of_sale(sale.id).await.unwrap().unwrap(), sale)
}

async fn to_check(app: &Application, o: &Offline) -> Vec<Value> {
    let page = owner_page(app, &o.kit, "/queue").await;
    page.prop("to_check").unwrap().as_array().unwrap().clone()
}

#[laravel::test]
async fn f024_as8_11_what_came_after_the_release_is_listed(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let (order, _) = first(&app, &o).await;
    releases(&order).await;
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    assert_eq!(outcomes(&app, &[rush]).await, ["stored"]);
    let listed = json!([{ "order_id": order.id, "number": 2, "what": "added_after_release" }]);
    assert_eq!(json!(to_check(&app, &o).await), listed);
}

#[laravel::test]
async fn f024_as8_11_what_came_after_the_void_is_listed_until_it_is_voided(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let (order, sale) = first(&app, &o).await;
    voids(&app, &o.kit, &sale).await;
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    assert_eq!(outcomes(&app, &[rush]).await, ["stored"]);
    let listed = json!([{ "order_id": order.id, "number": 2, "what": "added_after_void" }]);
    assert_eq!(json!(to_check(&app, &o).await), listed);

    voids(&app, &o.kit, &last_sale().await).await;
    assert!(to_check(&app, &o).await.is_empty());
}

/// The tablet was offline for longer than the owner's list goes back.
#[laravel::test]
async fn f024_as8_11_what_came_after_a_long_time_offline_is_listed(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let (order, _) = first(&app, &o).await;
    releases(&order).await;
    app.travel(40.days());
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    assert_eq!(outcomes(&app, &[rush]).await, ["stored"]);
    let listed = json!([{ "order_id": order.id, "number": 2, "what": "added_after_release" }]);
    assert_eq!(json!(to_check(&app, &o).await), listed);
}

#[laravel::test]
async fn f024_as8_11_one_only_added_twice_names_the_single_item(app: Application) {
    let o = Box::pin(offline(&app)).await;
    let (order, _) = first(&app, &o).await;
    let sole = o.adds(3, 2, taken(2, &o.care.sole, 1, SOLE));
    assert_eq!(outcomes(&app, &[sole]).await, ["stored"]);
    let listed = json!([{ "order_id": order.id, "number": 2, "what": "added_twice",
                          "item": "Sole Unyellowing", "with": "Deep Cleaning 2" }]);
    assert_eq!(json!(to_check(&app, &o).await), listed);
}

#[laravel::test]
async fn f024_as8_11_an_addition_in_time_is_not_listed(app: Application) {
    let o = Box::pin(offline(&app)).await;
    first(&app, &o).await;
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    assert_eq!(outcomes(&app, &[rush]).await, ["stored"]);
    assert!(to_check(&app, &o).await.is_empty());
}

/// Two tablets took all that was owed: that is one thing to look at, with the whole amount.
#[laravel::test]
async fn f024_as8_6_an_order_paid_twice_is_listed_once(app: Application) {
    let (o, ben) = Box::pin(offline_of_two(&app)).await;
    let (order, sale) = first(&app, &o).await;
    let rush = o.adds(3, 2, taken(1, &o.care.rush, 1, RUSH));
    assert_eq!(outcomes(&app, &[rush]).await, ["stored"]);
    let extra = last_sale().await;
    let all = 2 * DEEP + SOLE + RUSH;
    let paid = |shift: i64| {
        json!({ "order": { "id": order.id }, "payment": "cash", "amount_minor": all,
                "sales": [{ "id": sale.id }, { "id": extra.id }], "shift": { "key": key(shift) } })
    };
    let at = o.from + 5 * MINUTE;
    let first = [o.ana.record(4, "payment", at, paid(1))];
    assert_eq!(outcomes(&app, &first).await, ["stored"]);
    let second = [
        ben.record(51, "shift_open", o.from, opening()),
        ben.record(52, "payment", at + MINUTE, paid(51)),
    ];
    assert_eq!(
        outcomes_from(&app, SECOND_TOKEN, &second).await,
        ["stored", "stored"]
    );

    let listed = to_check(&app, &o).await;
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!(listed[0]["order_id"], json!(order.id));
    assert_eq!(listed[0]["what"], "paid_twice");
    assert_eq!(listed[0]["amount"]["minor"], all);
    assert_eq!(listed[0]["at_ms"], at);
}
