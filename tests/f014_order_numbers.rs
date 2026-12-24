//! 014 research R8: the numbers of orders. A tablet has its own before it sells, no two devices
//! give the same, and a number comes back only when no bag has it any more.

mod f013_common;

use app::actions::order_numbers::give;
use app::actions::phones;
use app::models::{HeldName, OrderName, OrderNumber, Outcome, Phone, PhoneRecord, Sale};
use app::support::now_ms;
use f013_common::f010::f003::{self, queue};
use f013_common::f010::{self, Kit, PHONE_TOKEN, api_post, kit, only, record, stored};
use f013_common::{MINUTE, hour, key, opening, outcomes, second_tablet};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const DAY: i64 = 86_400_000;

async fn numbers(phone: &Phone) -> Vec<i64> {
    give(phone, now_ms()).await.unwrap()
}

/// The shop gave `number` last, on the web and to an order nobody has.
async fn given_last(kit: &Kit, number: i64) {
    create!(OrderNumber {
        shop_id: kit.pos.shop.id,
        number,
        phone_id: None,
        given_ms: now_ms() + 1,
    })
    .await
    .unwrap();
}

fn wash(kit: &Kit, number: Value) -> Value {
    json!({
        "payment": "cash",
        "order_number": number,
        "lines": [{ "item_id": kit.pos.wash.id, "quantity": 1, "shown_minor": 6_000 }],
    })
}

/// The kit with ana signed in and her shift open.
async fn opened(app: &Application) -> (Kit, String) {
    let kit = kit().await;
    f003::open_shift(app, &kit.pos.ana, &kit.pos).await;
    (kit, f010::sign_in(app, "ana").await)
}

#[laravel::test]
async fn f014_as6_6_a_tablet_has_200_numbers_and_gets_those_it_used_again(app: Application) {
    let (kit, token) = opened(&app).await;
    let ask = async || {
        let answer = api_post(&app, "/order-numbers", &token, json!({}))
            .header("x-wattlark-phone", PHONE_TOKEN)
            .await;
        answer.assert_ok();
        serde_json::from_value::<Vec<i64>>(answer.json()["numbers"].clone()).unwrap()
    };
    let first: Vec<i64> = (1..=200).collect();
    assert_eq!(ask().await, first);
    assert_eq!(ask().await, first, "an answer that was lost comes again");

    stored(&app, &token, "sale", wash(&kit, json!(1))).await;
    stored(&app, &token, "sale", wash(&kit, json!(5))).await;
    let after = ask().await;
    assert_eq!(after.len(), 200);
    assert_eq!(after[..4], [2, 3, 4, 6]);
    assert_eq!(after[198..], [201, 202]);
}

#[laravel::test]
async fn f014_as6_6_the_number_of_a_held_sale_is_not_given_again_until_it_is_refused(
    app: Application,
) {
    let (kit, ana, from) = hour(&app).await;
    let mut wrong = wash(&kit, json!(1));
    wrong["shift"] = json!({ "key": key(1) });
    wrong["lines"][0]["shown_minor"] = json!(6_100);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, wrong),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored", "unknown_price"]);
    let given = numbers(&kit.phone).await;
    assert_eq!((given[0], given.len()), (2, 200), "it is on a bag");

    let sale = PhoneRecord::query().filter(PhoneRecord::record_key.eq(key(2)));
    let sale = sale.first_or_fail().await.unwrap().id;
    app.post(format!("/held-records/{sale}/decision"))
        .acting_as(&kit.pos.owner)
        .form([("outcome", "refuse"), ("reason", "Entered twice")])
        .await
        .assert_redirect();
    assert_eq!(numbers(&kit.phone).await[0], 1);
}

#[laravel::test]
async fn f014_as6_6_after_9999_the_round_starts_again(_app: Application) {
    let kit = kit().await;
    given_last(&kit, 9_998).await;
    let given = numbers(&kit.phone).await;
    assert_eq!(given.len(), 200);
    assert_eq!(given[..3], [9_999, 1, 2]);
    assert_eq!(given[199], 199);

    let other = second_tablet(&kit).await;
    assert_eq!(numbers(&other).await[..2], [200, 201]);
}

#[laravel::test]
async fn f014_as6_6_a_number_that_is_still_on_a_bag_is_not_given(app: Application) {
    let (kit, token) = opened(&app).await;
    numbers(&kit.phone).await;
    for number in 1..=4 {
        stored(&app, &token, "sale", wash(&kit, json!(number))).await;
    }
    let sales = Sale::query().order_by(Sale::ts_ms).get().await.unwrap();
    let mut orders = Vec::new();
    for sale in &sales {
        orders.push(queue::order_of(sale).await);
    }
    // 1 stays in the queue. 2 and 3 were released 31 and 29 days before; 4 was voided 31 days
    // before and never put in.
    let now = now_ms() + 40 * DAY;
    queue::released(&sales[1], &orders[1], now - 31 * DAY).await;
    queue::released(&sales[2], &orders[2], now - 29 * DAY).await;
    app.travel((9 * 24).hours());
    f003::void(&kit.pos, &sales[3], Some(Outcome::Approve)).await;
    app.travel((31 * 24).hours());

    given_last(&kit, 9_999).await;
    let other = second_tablet(&kit).await;
    let given = numbers(&other).await;
    assert_eq!(given[..3], [2, 4, 201], "5 to 200 are the first tablet's");
}

#[laravel::test]
async fn f014_as6_6_a_revoked_tablets_numbers_rest_for_30_days(app: Application) {
    let kit = kit().await;
    numbers(&kit.phone).await;
    phones::revoke(kit.pos.owner.id, &kit.phone, now_ms())
        .await
        .unwrap();
    given_last(&kit, 9_999).await;
    app.travel((29 * 24).hours());
    let other = second_tablet(&kit).await;
    assert_eq!(numbers(&other).await[0], 201);

    given_last(&kit, 9_999).await;
    app.travel((2 * 24).hours());
    phones::revoke(kit.pos.owner.id, &other, now_ms())
        .await
        .unwrap();
    let third = Phone::factory()
        .recycle(&kit.pos.shop)
        .recycle(&kit.pos.owner)
        .token("third-token-0123456789abcdefghijklmnopqrstuv")
        .create()
        .await
        .unwrap();
    assert_eq!(numbers(&third).await[..2], [1, 2]);
}

#[laravel::test]
async fn f014_as6_6_two_tablets_asking_at_once_never_share_a_number(_app: Application) {
    let kit = kit().await;
    let other = second_tablet(&kit).await;
    let (one, two) = tokio::join!(numbers(&kit.phone), numbers(&other));
    let mut all = [one, two].concat();
    all.sort_unstable();
    assert_eq!(all, (1..=400).collect::<Vec<_>>());
}

#[laravel::test]
async fn f014_as6_6_a_number_that_is_not_the_tablets_to_give_is_refused(app: Application) {
    let (kit, token) = opened(&app).await;
    numbers(&kit.phone).await;
    let other = second_tablet(&kit).await;
    let anothers = numbers(&other).await[0];
    stored(&app, &token, "sale", wash(&kit, json!(1))).await;
    for number in [json!(anothers), json!(1), json!(9_000), Value::Null] {
        let answer = record(&app, &token, "sale", wash(&kit, number)).await;
        assert_eq!(only(&answer, "refused")["code"], "invalid");
    }
    assert_eq!(f003::count("orders").await, 1);
}

#[laravel::test]
async fn f014_as6_6_a_waited_sale_with_such_a_number_is_held(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let sale = |seq: i64, number: Value| {
        let mut data = wash(&kit, number);
        data["shift"] = json!({ "key": key(1) });
        let mut record = ana.record(seq, "sale", from + seq * MINUTE, data);
        record["name"] = json!("Mrs. Reyes");
        record
    };
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        sale(2, json!(1)),
        sale(3, json!(1)),
        sale(4, Value::Null),
    ];
    let held = "cannot_store";
    assert_eq!(
        outcomes(&app, &sent).await,
        ["stored", "stored", held, held]
    );
    assert_eq!(f003::count("orders").await, 1);
    let name = OrderName::query().first_or_fail().await.unwrap();
    assert_eq!(name.name, "Mrs. Reyes");
    let waiting = HeldName::query().get().await.unwrap();
    assert_eq!(waiting.len(), 2);
}
