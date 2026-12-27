//! 014 US1, US6: a sale says which order it made, wherever it is shown, and a shift on the tablet
//! what is not paid (contracts/attendant-api.md "Changed shapes").

use crate::f014_tablet;

use app::actions::sales::NewLine;
use app::models::LaterPayment;
use f014_tablet::f010::{api_get, f003};
use f014_tablet::f013::{counted, owner_sells_line, sachets, shift_of};
use f014_tablet::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn wash(kit: &Kit, order: i64) -> Value {
    let mut sale = sachets(kit, 1);
    sale["order_number"] = json!(order);
    sale["lines"][0] = json!({ "item_id": kit.pos.wash.id, "quantity": 1, "shown_minor": 6_000 });
    sale
}

fn named(ana: &Signed, seq: i64, made_ms: i64, data: Value) -> Value {
    let mut record = ana.record(seq, "sale", made_ms, data);
    record["name"] = json!("Mrs. Reyes");
    record
}

#[laravel::test]
async fn f014_as1_2_the_answer_to_a_sale_has_its_order(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let open = [ana.record(1, "shift_open", from, opening())];
    assert_eq!(outcomes(&app, &open).await, ["stored"]);
    let sold = stored(&app, &ana.token, "sale", wash(&kit, 7)).await;
    assert_eq!(sold["order"]["number"], 7);
    let plain = stored(&app, &ana.token, "sale", sachets(&kit, 1)).await;
    assert_eq!(plain.get("order"), None);

    let shift = api_get(&app, "/shifts/current", &ana.token).await.json();
    let orders = shift["sales"].as_array().unwrap().iter();
    let numbers: Vec<_> = orders.map(|s| s["order"]["number"].as_i64()).collect();
    assert_eq!(numbers, [None, Some(7)]);
}

#[laravel::test]
async fn f014_as1_7_the_owners_lists_show_the_order_of_a_sale(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let open = [ana.record(1, "shift_open", from, opening())];
    assert_eq!(outcomes(&app, &open).await, ["stored"]);
    let shift = shift_of(1).await;
    let line = |item, shown_minor| NewLine {
        item_id: item,
        quantity: 1,
        shown_minor,
        parts: Vec::new(),
        asked: None,
        taken: Default::default(),
        add_ons: Vec::new(),
    };
    owner_sells_line(&kit, Some(&shift), line(kit.pos.wash.id, 6_000)).await;
    owner_sells_line(&kit, Some(&shift), line(kit.product.id, 1_500)).await;

    let page = app
        .get(kit.pos.path("/counter"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let sales = page.prop("sales").unwrap().as_array().unwrap();
    let mut numbers: Vec<_> = sales
        .iter()
        .map(|s| s["order"]["number"].as_i64())
        .collect();
    numbers.sort_unstable();
    assert_eq!(numbers, [None, Some(201)]);
}

#[laravel::test]
async fn f014_as6_6_a_held_sale_shows_its_number_and_name_and_keeps_both_when_accepted(
    app: Application,
) {
    let (kit, ana, from) = hour(&app).await;
    let mut dear = wash(&kit, 3);
    dear["lines"][0]["shown_minor"] = json!(5_999);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        named(&ana, 2, from + MINUTE, dear.clone()),
        named(&ana, 3, from + 2 * MINUTE, dear),
    ];
    let held = "unknown_price";
    assert_eq!(outcomes(&app, &sent).await, ["stored", held, held]);

    let page = async || {
        app.get(kit.pos.path("/held"))
            .acting_as(&kit.pos.owner)
            .await
            .assert_inertia()
    };
    let rows = |page: &laravel::inertia::AssertablePage, list: &str| {
        page.prop(list).unwrap().as_array().unwrap().clone()
    };
    let waiting = rows(&page().await, "open");
    for row in &waiting {
        assert_eq!(row["content"]["order_number"], 3);
        assert_eq!(row["content"]["name"], "Mrs. Reyes");
    }
    for (row, outcome) in waiting.iter().zip(["refuse", "accept"]) {
        app.post(format!("/held/{}/decision", row["id"].as_str().unwrap()))
            .acting_as(&kit.pos.owner)
            .form([
                ("outcome", outcome),
                ("reason", "Asked ana"),
                ("anyway", "1"),
            ])
            .await
            .assert_redirect();
    }
    let decided = rows(&page().await, "decided");
    let name = |outcome: &str| {
        let row = decided.iter().find(|r| r["decision"]["outcome"] == outcome);
        row.unwrap()["content"]["name"].clone()
    };
    assert_eq!(name("accept"), "Mrs. Reyes");
    assert_eq!(name("refuse"), Value::Null);
    assert_eq!(f003::count("held_names").await, 0);
    assert_eq!(f003::count("orders").await, 1);
}

#[laravel::test]
async fn f014_fr033_a_shift_on_the_tablet_tells_what_is_not_paid_and_what_came_for_earlier_sales(
    app: Application,
) {
    let (kit, ana, from) = hour(&app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
        ana.record(3, "shift_close", from + 2 * MINUTE, counted(1, 50_000)),
        ana.record(4, "shift_open", from + 3 * MINUTE, opening()),
        ana.record(5, "sale", from + 4 * MINUTE, unpaid(&kit, 4, 2)),
        ana.record(6, "sale", from + 5 * MINUTE, unpaid(&kit, 4, 3)),
        ana.record(7, "sale", from + 6 * MINUTE, laundry(&kit, 4, 4, 1, 0)),
        ana.record(8, "payment", from + 7 * MINUTE, paid(2, 4)),
        ana.record(9, "payment", from + 8 * MINUTE, paid(6, 4)),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 9]);

    let ana = f013::sign_in(&app, "ana").await;
    let shift = api_get(&app, "/shifts/current", &ana.token).await.json();
    let sales = shift["sales"].as_array().unwrap();
    let mut told: Vec<_> = sales
        .iter()
        .map(|s| (s["order"]["number"].as_i64(), s["paid"].as_str().unwrap()))
        .collect();
    told.sort_unstable();
    assert_eq!(
        told,
        [
            (Some(2), "not_paid"),
            (Some(3), "later"),
            (Some(4), "at_once")
        ]
    );
    assert_eq!(sales[0]["lines"][0].get("machine"), None);
    // How the shift was paid for its own order, which `earlier` leaves out.
    let of = |number: i64| {
        sales
            .iter()
            .find(|s| s["order"]["number"] == number)
            .unwrap()
    };
    let taken = &of(3)["taken"];
    assert_eq!(taken["key"], key(9));
    assert_eq!(taken["amount_minor"], 6_000);
    assert_eq!([of(2).get("taken"), of(4).get("taken")], [None, None]);

    let order_of =
        async |number: i64| json!({ "id": order(number).await.order.id, "number": number });
    let not_paid = json!([{ "order": order_of(2).await, "total_minor": 6_000 }]);
    let earlier = LaterPayment::query().filter(LaterPayment::submit_key.eq(key(8)));
    let mut earlier = json!([{
        "id": earlier.first_or_fail().await.unwrap().id, "key": key(8), "order": order_of(1).await,
        "ts_ms": from + 7 * MINUTE, "amount_minor": 6_000,
    }]);
    // What was in it is in f018_shift.
    earlier[0]["sale"] = shift["earlier"][0]["sale"].clone();
    let closing = counted(4, 68_000);
    let closed = stored(&app, &ana.token, "shift_close", closing).await;
    for shape in [&shift, &closed["summary"]] {
        assert_eq!(shape["not_paid"], not_paid);
        assert_eq!(shape["earlier"], earlier);
    }
    // Its float, one wash paid at once and two later payments.
    assert_eq!(closed["summary"]["expected_minor"], 68_000);
}
