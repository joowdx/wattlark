//! 014 US4: the owner's check counts a load in the machine it was put in, at the time it was first
//! put in, and says what no machine has.

use crate::f003_common;
use crate::f004_common;

use app::models::{Machine, MachineKind, Order, Outcome, Payment, QueueStep, Sale, Shift, User};
use app::services::shift_totals;
use f003_common::queue::{Step, order_of};
use f004_common::{Kit, kit, row, sale};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const HINT: &str = "A sold load may have been started without being marked.";

/// An order of `washes` or of `dries`, with nothing put in yet.
async fn sold(k: &Kit, shift: &Shift, m: &Machine, runs: i64, at: &str) -> (Sale, Order) {
    let item = match m.kind {
        MachineKind::Washer => &k.p.wash,
        MachineKind::Dryer => &k.p.dry,
    };
    let sale = sale(shift, item, None, runs, k.at(at)).await;
    let order = order_of(&sale).await;
    (sale, order)
}

async fn put_in(k: &Kit, (sale, order): &(Sale, Order), m: &Machine, no: i64, by: &User, at: &str) {
    let step = Step {
        run: Some((m.kind, no)),
        machine: Some(m.id),
        ..Step::new(QueueStep::PutIn)
    };
    step.save_by(sale, order, by.id, k.at(at)).await;
}

async fn check(app: &Application, k: &Kit, shift: &Shift) -> AssertablePage {
    k.page(app, &Kit::shift_url(shift)).await
}

/// What the check says of `machine`: sold, counted and the verdict.
fn says(page: &AssertablePage, machine: &str) -> (i64, i64, String) {
    let row = row(page, machine);
    (
        row["sold"].as_i64().unwrap(),
        row["counted"].as_i64().unwrap(),
        row["verdict"].as_str().unwrap().to_owned(),
    )
}

fn matching(n: i64) -> (i64, i64, String) {
    (n, n, "matches".to_owned())
}

fn waiting(page: &AssertablePage) -> Value {
    page.prop("loads.waiting").cloned().expect("loads.waiting")
}

fn not_done(page: &AssertablePage) -> Vec<Value> {
    let list = page.prop("loads.not_done").and_then(Value::as_array);
    list.cloned().expect("loads.not_done")
}

#[laravel::test]
async fn f014_as4_1_three_put_in_and_three_counted_match(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let order = sold(&k, &shift, &k.washer1, 3, "08:05").await;
    for (no, put, start, end) in [
        (1, "08:10", "08:11", "08:50"),
        (2, "09:00", "09:02", "09:40"),
        (3, "10:00", "10:00", "10:40"),
    ] {
        put_in(&k, &order, &k.washer1, no, &k.p.ana, put).await;
        k.cycle(&k.washer1, start, end).await;
    }
    let shift = k.close(&shift, "12:00").await;

    let page = check(&app, &k, &shift).await;
    assert_eq!(says(&page, "Washer 1"), matching(3));
    assert_eq!(row(&page, "Washer 1")["verdict_label"], "Matches");
    assert_eq!(waiting(&page), json!({ "washes": 0, "dries": 0 }));
}

#[laravel::test]
async fn f014_as4_2_a_run_counts_in_the_shift_it_was_put_in(app: Application) {
    let k = kit(&app).await;
    let jun = k.shift(&k.p.ben, "08:00").await;
    let order = sold(&k, &jun, &k.washer2, 1, "11:50").await;
    let jun = k.close(&jun, "12:00").await;
    let ana = k.shift(&k.p.ana, "12:05").await;
    put_in(&k, &order, &k.washer2, 1, &k.p.ana, "12:10").await;
    k.cycle(&k.washer2, "12:11", "12:50").await;
    let ana = k.close(&ana, "18:00").await;

    let first = check(&app, &k, &jun).await;
    assert_eq!(waiting(&first), json!({ "washes": 1, "dries": 0 }));
    assert_eq!(first.prop("totals.sold"), Some(&json!(0)));
    assert_eq!(first.prop("totals.counted"), Some(&json!(0)));

    let second = check(&app, &k, &ana).await;
    assert_eq!(says(&second, "Washer 2"), matching(1));
    assert_eq!(waiting(&second), json!({ "washes": 0, "dries": 0 }));

    let totals = shift_totals::of(&[jun.clone(), ana.clone()]).await.unwrap();
    assert_eq!(totals[&jun.id].cash_minor, 6_000);
    assert_eq!(totals[&ana.id].cash_minor, 0);
}

#[laravel::test]
async fn f014_as4_3_what_waits_is_listed_apart_from_every_machine(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let washes = sold(&k, &shift, &k.washer1, 3, "08:05").await;
    sold(&k, &shift, &k.dryer1, 1, "08:06").await;
    put_in(&k, &washes, &k.washer1, 1, &k.p.ana, "08:10").await;
    k.cycle(&k.washer1, "08:11", "08:50").await;
    let voided = sold(&k, &shift, &k.washer1, 2, "09:00").await;
    k.void(&voided.0, Some((Outcome::Approve, "09:10")), "09:05")
        .await;
    let shift = k.close(&shift, "12:00").await;

    for page in [
        check(&app, &k, &shift).await,
        k.page(
            &app,
            &k.p.path("/reconciliations?from=2026-12-01&to=2026-12-01"),
        )
        .await,
    ] {
        assert_eq!(waiting(&page), json!({ "washes": 2, "dries": 1 }));
        assert_eq!(says(&page, "Washer 1"), matching(1));
        assert_eq!(says(&page, "Dryer 1"), matching(0));
        assert_eq!(page.prop("totals.sold"), Some(&json!(1)));
    }
}

#[laravel::test]
async fn f014_as4_4_a_waiting_load_may_have_been_started_unmarked(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    sold(&k, &shift, &k.washer1, 1, "08:05").await;
    k.cycle(&k.washer1, "08:11", "08:50").await;
    k.cycle(&k.dryer1, "09:11", "09:50").await;
    let shift = k.close(&shift, "12:00").await;

    let page = check(&app, &k, &shift).await;
    let washer = row(&page, "Washer 1");
    assert_eq!(washer["verdict_label"], "1 more counted than sold");
    assert_eq!(washer["hint_label"], HINT);
    // No dry waits, so the dryer's cycle is what it always was.
    let dryer = row(&page, "Dryer 1");
    assert_eq!(dryer["verdict_label"], "1 more counted than sold");
    assert_eq!(dryer["hint_label"], Value::Null);
}

#[laravel::test]
async fn f014_as4_5_with_none_waiting_it_is_a_possible_unpaid_run(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let order = sold(&k, &shift, &k.washer1, 1, "08:05").await;
    put_in(&k, &order, &k.washer1, 1, &k.p.ana, "08:10").await;
    k.cycle(&k.washer1, "08:11", "08:50").await;
    k.cycle(&k.washer1, "09:00", "09:40").await;
    let shift = k.close(&shift, "12:00").await;

    let washer = row(&check(&app, &k, &shift).await, "Washer 1");
    assert_eq!(washer["causes_label"], "a possible unpaid run");
    assert_eq!(washer["hint_label"], Value::Null);
}

#[laravel::test]
async fn f014_as4_6_a_moved_run_counts_once_where_it_was(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let order = sold(&k, &shift, &k.washer1, 1, "08:05").await;
    put_in(&k, &order, &k.washer1, 1, &k.p.ana, "08:10").await;
    k.cycle(&k.washer2, "08:11", "08:50").await;
    let shift = k.close(&shift, "12:00").await;
    let moved = Step {
        run: Some((MachineKind::Washer, 1)),
        machine: Some(k.washer2.id),
        ..Step::new(QueueStep::Move)
    };
    // Corrected in the evening, it stays in the shift it was put in.
    moved.save(&order.0, &order.1, k.at("19:00")).await;

    let page = check(&app, &k, &shift).await;
    assert_eq!(says(&page, "Washer 2"), matching(1));
    assert_eq!(says(&page, "Washer 1"), matching(0));
    let href = row(&page, "Washer 2")["href"].as_str().unwrap().to_owned();
    let line = k.page(&app, &href).await;
    let put_in = &line.prop("entries").unwrap()[0];
    assert_eq!(put_in["ts_ms"], k.at("08:10"));
    assert_eq!(put_in["number"], order.1.number);
}

#[laravel::test]
async fn f014_as4_7_a_run_not_done_is_listed_with_its_reason(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let said = sold(&k, &shift, &k.dryer1, 1, "08:05").await;
    let step = Step {
        run: Some((MachineKind::Dryer, 1)),
        reason: Some("Taken home wet"),
        ..Step::new(QueueStep::NotDone)
    };
    step.save(&said.0, &said.1, k.at("08:30")).await;
    let early = sold(&k, &shift, &k.washer1, 1, "09:05").await;
    let step = Step {
        reason: Some("Changed their mind"),
        ..Step::new(QueueStep::Released)
    };
    step.save(&early.0, &early.1, k.at("09:30")).await;
    let shift = k.close(&shift, "12:00").await;

    let page = check(&app, &k, &shift).await;
    assert_eq!(waiting(&page), json!({ "washes": 0, "dries": 0 }));
    assert_eq!(page.prop("totals.sold"), Some(&json!(0)));
    let ana = &k.p.ana.username;
    assert_eq!(
        not_done(&page),
        [
            json!({
                "order_id": said.1.id, "number": said.1.number, "kind": "dryer",
                "reason": "Taken home wet", "attendant": ana, "ts_ms": k.at("08:30"),
            }),
            json!({
                "order_id": early.1.id, "number": early.1.number, "kind": "washer",
                "reason": "Changed their mind", "attendant": ana, "ts_ms": k.at("09:30"),
            }),
        ]
    );
}

#[laravel::test]
async fn f014_as4_8_no_run_of_a_voided_sale_counts(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let order = sold(&k, &shift, &k.washer1, 2, "08:05").await;
    put_in(&k, &order, &k.washer1, 1, &k.p.ana, "08:10").await;
    k.void(&order.0, Some((Outcome::Approve, "08:40")), "08:30")
        .await;
    let shift = k.close(&shift, "12:00").await;

    let page = check(&app, &k, &shift).await;
    let washer = row(&page, "Washer 1");
    assert_eq!((&washer["sold"], &washer["voided"]), (&json!(0), &json!(1)));
    assert_eq!(waiting(&page), json!({ "washes": 0, "dries": 0 }));
    assert_eq!(not_done(&page), [] as [Value; 0]);
    let line = k.page(&app, washer["href"].as_str().unwrap()).await;
    let list = line.prop("entries").and_then(Value::as_array).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["state_label"], "Voided");
}

#[laravel::test]
async fn f014_as4_9_a_run_not_paid_yet_counts_and_is_named(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let paid = sold(&k, &shift, &k.washer1, 1, "08:05").await;
    put_in(&k, &paid, &k.washer1, 1, &k.p.ana, "08:10").await;
    k.cycle(&k.washer1, "08:11", "08:50").await;
    let later = later_sale(&k, &shift, "09:00").await;
    put_in(&k, &later, &k.washer1, 1, &k.p.ana, "09:10").await;
    k.cycle(&k.washer1, "09:11", "09:50").await;
    let shift = k.close(&shift, "12:00").await;

    let page = check(&app, &k, &shift).await;
    assert_eq!(says(&page, "Washer 1"), matching(2));
    let washer = row(&page, "Washer 1");
    assert_eq!(washer["owed"], 1);
    let line = k.page(&app, washer["href"].as_str().unwrap()).await;
    let list = line.prop("entries").and_then(Value::as_array).unwrap();
    let owed: Vec<&Value> = list.iter().filter_map(|e| e.get("owed")).collect();
    assert_eq!(owed, [&json!(false), &json!(true)]);
}

/// One wash that the customer pays for later.
async fn later_sale(k: &Kit, shift: &Shift, at: &str) -> (Sale, Order) {
    let line = app::models::LineSpec {
        item_id: k.p.wash.id,
        item_name: k.p.wash.name.clone(),
        item_kind: k.p.wash.kind,
        quantity: 1,
        unit_price_minor: 6_000,
    };
    let (shop, shift_id, by, ts) = (shift.shop_id, shift.id, shift.opened_by, k.at(at));
    let sale = Sale::factory()
        .state(move |s, _| {
            s.shop_id(shop)
                .shift_id(shift_id)
                .recorded_by(by)
                .payment(Payment::Later)
                .ts_ms(ts)
                .arrived_ms(ts)
        })
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    let order = order_of(&sale).await;
    (sale, order)
}

/// Its cycle starts after the close, in the grace time of 004: both count in the shift that closed.
#[laravel::test]
async fn f014_fr022_a_run_put_in_minutes_before_the_closing(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let order = sold(&k, &shift, &k.washer1, 2, "11:40").await;
    put_in(&k, &order, &k.washer1, 1, &k.p.ana, "11:58").await;
    let shift = k.close(&shift, "12:00").await;
    k.cycle(&k.washer1, "12:03", "12:40").await;
    // Marked after the close too, it is not waiting any more.
    put_in(&k, &order, &k.washer2, 2, &k.p.ana, "12:05").await;
    k.cycle(&k.washer2, "12:06", "12:45").await;

    let page = check(&app, &k, &shift).await;
    assert_eq!(says(&page, "Washer 1"), matching(1));
    assert_eq!(says(&page, "Washer 2"), matching(1));
    assert_eq!(waiting(&page), json!({ "washes": 0, "dries": 0 }));
}

#[laravel::test]
async fn f014_fr022_a_release_taken_back_leaves_the_run_waiting(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let (sale, order) = sold(&k, &shift, &k.washer1, 1, "08:05").await;
    let release = Step {
        reason: Some("Wrong bag"),
        ..Step::new(QueueStep::Released)
    };
    let release = release.save(&sale, &order, k.at("08:30")).await;
    let undo = Step {
        undoes: Some(release.id),
        reason: Some("It was another order"),
        ..Step::new(QueueStep::Undo)
    };
    undo.save(&sale, &order, k.at("08:40")).await;
    let shift = k.close(&shift, "12:00").await;

    let page = check(&app, &k, &shift).await;
    assert_eq!(waiting(&page), json!({ "washes": 1, "dries": 0 }));
    assert_eq!(not_done(&page), [] as [Value; 0]);
}

/// Each brings its own run, so the one cycle they shared is one too few.
#[laravel::test]
async fn f014_fr022_two_orders_sharing_one_dryer(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    for at in ["08:05", "08:06"] {
        let order = sold(&k, &shift, &k.dryer1, 1, at).await;
        put_in(&k, &order, &k.dryer1, 1, &k.p.ana, "08:10").await;
    }
    k.cycle(&k.dryer1, "08:11", "08:50").await;
    let shift = k.close(&shift, "12:00").await;

    let dryer = row(&check(&app, &k, &shift).await, "Dryer 1");
    assert_eq!((&dryer["sold"], &dryer["counted"]), (&json!(2), &json!(1)));
    assert_eq!(dryer["verdict"], "more_sold");
}
