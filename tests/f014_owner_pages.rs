//! 014 US5: the owner sees what became of every order, and works on it like an attendant.

mod f014_common;

use app::actions::{Made, void_requests};
use app::models::{MachineKind, Order, Phone, QueueStep};
use app::services::order_replay::Stage;
use app::support::shop_time;
use f014_common::f003::open_shift;
use f014_common::f003::queue::Step;
use f014_common::*;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY: i64 = 24 * 60 * MIN;

async fn opened(f: &Floor<'_>, url: &str) -> AssertablePage {
    f.app
        .get(url)
        .acting_as(&f.p.owner)
        .await
        .assert_ok()
        .assert_inertia()
}

async fn order_page(f: &Floor<'_>, order: &Order) -> AssertablePage {
    opened(f, &format!("/orders/{}", order.id)).await
}

/// `field` of each row of the list `prop`.
fn column(page: &AssertablePage, prop: &str, field: &str) -> Vec<Value> {
    let rows = page.prop(prop).unwrap().as_array().unwrap();
    rows.iter().map(|row| row[field].clone()).collect()
}

/// The shop's date `ms` falls on.
fn date(f: &Floor<'_>, ms: i64) -> String {
    shop_time::local_text(ms, &f.p.shop.time_zone).unwrap()[..10].to_owned()
}

#[laravel::test]
async fn f014_as5_1_the_web_shows_each_order_as_its_steps_made_it(app: Application) {
    let f = floor(&app).await;
    let waiting = f.sell(1, 1, Some("Ana")).await;
    let washing = f.sell(2, 0, None).await;
    f.marked(&washing, &[put_in(wash(1), &f.p.washer)]).await;
    f.marked(&washing, &[put_in(wash(2), &f.washer2)]).await;

    let queue = f.page().await;
    for (at, order) in [&waiting, &washing].into_iter().enumerate() {
        let page = order_page(&f, order).await;
        page.component("Queue/Order")
            .equals("order.stage", json!(f.stage(order).await));
        assert_eq!(
            page.prop("order"),
            queue.prop(&format!("orders.{at}")),
            "the order's page and the queue say the same"
        );
    }
}

#[laravel::test]
async fn f014_as5_2_the_owner_marks_every_step_with_and_without_a_shift(app: Application) {
    let f = floor(&app).await;
    for shift in [false, true] {
        let order = f.sell(1, 1, None).await;
        if shift {
            open_shift(&app, &f.p.ana, &f.p).await;
        }
        for steps in [
            vec![put_in(wash(1), &f.p.washer)],
            vec![json!({ "step": "move", "run": wash(1), "machine_id": f.washer2.id })],
            vec![on("still_in", wash(1))],
            vec![on("take_out", wash(1))],
            vec![because(on("not_done", dry(1)), "Hangs it at home")],
            vec![step("packed")],
            vec![step("released")],
        ] {
            f.marked(&order, &steps).await;
        }
        f.undone(&order, Some("Wrong bag"))
            .await
            .equals("errors", json!({}));
        assert_eq!(f.stage(&order).await, Stage::Ready);
        let by = entries(&order).await;
        assert_eq!(by.len(), 8);
        assert!(by.iter().all(|e| e.user_id == f.p.owner.id));
    }
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as5_3_every_step_is_listed_with_who_when_and_on_which_tablet(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, Some("Ana")).await;
    let sale = f.sale(&order).await;
    let tablet = Phone::factory()
        .recycle(&f.p.shop)
        .state(|p, _| p.name("Tablet 1"))
        .create()
        .await
        .unwrap();
    let on_washer = |machine: Uuid| Step {
        run: Some((MachineKind::Washer, 1)),
        machine: Some(machine),
        ..Step::new(QueueStep::PutIn)
    };
    let at = f.now();
    let first = Step {
        from: Some((tablet.id, 10 * MIN)),
        ..on_washer(f.p.washer.id)
    };
    first.save_by(&sale, &order, f.p.ana.id, at).await;
    on_washer(f.washer2.id)
        .save_by(&sale, &order, f.p.ben.id, at + SEC)
        .await;
    f.wait(2 * SEC);
    f.marked(
        &order,
        &[because(on("not_done", dry(1)), "Hangs it at home")],
    )
    .await;
    f.undone(&order, None).await;

    let page = order_page(&f, &order).await;
    page.equals("order.name", "Ana")
        .equals("sale.id", json!(sale.id))
        .equals("sale.total.minor", 11_000)
        .equals("time_zone", f.p.shop.time_zone.as_str())
        .equals("steps.0.step", "named")
        .equals("steps.1.step", "put_in")
        .equals("steps.1.run", wash(1))
        .equals("steps.1.machine", "Washer 1")
        .equals("steps.1.by", f.p.ana.username.as_str())
        .equals("steps.1.device", "Tablet 1")
        .equals("steps.1.ts_ms", at)
        .equals("steps.1.arrived_ms", at + 10 * MIN)
        .equals("steps.1.late", true)
        .equals("steps.1.outcome", "stands")
        .equals("steps.2.by", f.p.ben.username.as_str())
        .equals("steps.2.device", json!(null))
        .equals("steps.2.late", false)
        .equals("steps.2.outcome", "no_effect")
        .equals("steps.2.why", "already_put_in")
        .equals("steps.3.step", "not_done")
        .equals("steps.3.reason", "Hangs it at home")
        .equals("steps.3.outcome", "taken_back")
        .equals("steps.4.step", "undo")
        .equals("steps.4.outcome", "stands");
    assert_eq!(page.prop("steps.4.undoes"), page.prop("steps.3.id"));
    assert_eq!(column(&page, "steps", "id").len(), 5);
}

#[laravel::test]
async fn f014_as5_3_an_order_says_that_its_sale_is_voided(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let sale = f.sale(&order).await;
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &Made::at(f.now()))
        .await
        .unwrap();
    f.wait(SEC);
    order_page(&f, &order)
        .await
        .equals("order.void", "voided")
        .equals("sale.voids.0.reason", "Wrong order");
}

#[laravel::test]
async fn f014_as5_1_an_order_can_be_marked_while_the_queue_opens_it(app: Application) {
    let f = floor(&app).await;
    let released = f.sell(1, 0, None).await;
    let voided = f.sell(1, 0, None).await;
    let can_mark = async |order: &Order| order_page(&f, order).await.prop("can_mark").cloned();
    assert_eq!(can_mark(&released).await, Some(json!(true)));

    let sale = f.sale(&voided).await;
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &Made::at(f.now()))
        .await
        .unwrap();
    f.marked(&released, &[because(step("released"), "Taken home")])
        .await;
    // A second passed with the step.
    f.wait(30 * DAY - SEC);
    assert_eq!(can_mark(&released).await, Some(json!(true)));
    assert_eq!(can_mark(&voided).await, Some(json!(false)), "it left");

    f.wait(SEC);
    assert_eq!(can_mark(&released).await, Some(json!(false)));
}

#[laravel::test]
async fn f014_as5_4_released_orders_are_listed_by_day_and_by_who_released_them(app: Application) {
    let f = floor(&app).await;
    let released = async |by: Uuid, reason: Option<&'static str>| {
        let order = f.sell(1, 0, None).await;
        let sale = f.sale(&order).await;
        if reason.is_none() {
            f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
            f.marked(&order, &[step("packed")]).await;
        }
        let release = Step {
            reason,
            ..Step::new(QueueStep::Released)
        };
        release.save_by(&sale, &order, by, f.now()).await;
        f.wait(SEC);
        order.number
    };
    let old = released(f.p.ana.id, None).await;
    let yesterday = date(&f, f.now());
    f.wait(DAY);
    let early = released(f.p.ana.id, Some("In a hurry")).await;
    let bens = released(f.p.ben.id, None).await;

    let url = f.p.path("/released-orders");
    let today = opened(&f, &url).await;
    today
        .component("Queue/Released")
        .equals("filters.day", date(&f, f.now()))
        .equals("orders.0.released.early", false)
        .equals("orders.0.released.by", f.p.ben.username.as_str())
        .equals("orders.1.released.early", true)
        .equals("orders.1.released.reason", "In a hurry");
    assert_eq!(column(&today, "orders", "number"), [bens, early]);
    let mut people = [&f.p.ana, &f.p.ben, &f.p.owner].map(|u| json!(u.username));
    people.sort_by_key(Value::to_string);
    assert_eq!(column(&today, "people", "username"), people);

    let of_ana = opened(&f, &format!("{url}?released_by={}", f.p.ana.id)).await;
    assert_eq!(column(&of_ana, "orders", "number"), [early]);
    let before = opened(&f, &format!("{url}?day={yesterday}")).await;
    assert_eq!(column(&before, "orders", "number"), [old]);
}

#[laravel::test]
async fn f014_as5_4_a_day_or_a_person_that_is_not_one_is_refused(app: Application) {
    let f = floor(&app).await;
    let url = f.p.path("/released-orders");
    let page = app
        .get(format!(
            "{url}?day=yesterday&released_by={}",
            f.p.stranger.id
        ))
        .acting_as(&f.p.owner)
        .await
        .assert_status(400)
        .assert_inertia();
    page.equals("filters.day", "yesterday")
        .equals("fields.day", "Enter a date as YYYY-MM-DD.")
        .equals(
            "fields.released_by",
            "Choose someone who works in this shop.",
        )
        .equals("orders", json!([]));
}

/// The machine named `name` on the status page.
async fn on_status(f: &Floor<'_>, name: &str) -> Value {
    let page = opened(f, &f.p.path("/status")).await;
    let machines = page.prop("machines").unwrap().as_array().unwrap();
    let machine = machines.iter().find(|m| m["name"] == name).unwrap();
    machine.clone()
}

#[laravel::test]
async fn f014_as5_5_status_shows_the_order_in_each_machine(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, Some("Ana")).await;
    assert_eq!(on_status(&f, "Washer 1").await["load"], json!(null));
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let held = json!([{ "id": order.id, "number": order.number, "name": "Ana" }]);
    assert_eq!(
        on_status(&f, "Washer 1").await["load"],
        json!({ "orders": held, "again": false })
    );
    assert_eq!(on_status(&f, "Washer 2").await["load"], json!(null));

    let started = f.starts(&f.p.washer).await;
    f.wait(30 * MIN);
    f.ends(&f.p.washer, started).await;
    f.wait(MIN);
    f.starts(&f.p.washer).await;
    f.wait(MIN);
    assert_eq!(
        on_status(&f, "Washer 1").await["load"],
        json!({ "orders": held, "again": true })
    );

    f.marked(&order, &[on("take_out", wash(1))]).await;
    assert_eq!(on_status(&f, "Washer 1").await["load"], json!(null));
}

#[laravel::test]
async fn f014_as5_5_a_machine_lists_the_orders_that_were_in_it(app: Application) {
    let f = floor(&app).await;
    let first = f.sell(1, 0, Some("Ana")).await;
    let second = f.sell(1, 1, None).await;
    let first_in = f.now();
    f.marked(&first, &[put_in(wash(1), &f.p.washer)]).await;
    f.wait(40 * MIN);
    let first_out = f.now();
    f.marked(&first, &[on("take_out", wash(1))]).await;
    let second_in = f.now();
    // Put in the wrong washer first: the correction counts, from when it was put in.
    f.marked(&second, &[put_in(wash(1), &f.washer2)]).await;
    f.marked(
        &second,
        &[json!({ "step": "move", "run": wash(1), "machine_id": f.p.washer.id })],
    )
    .await;

    let url = |id: Uuid| f.p.path(&format!("/machines/{id}/readings"));
    let page = opened(&f, &url(f.p.washer.id)).await;
    page.equals(
        "orders",
        json!([
            { "id": second.id, "number": second.number, "name": null,
              "from_ms": second_in, "to_ms": null },
            { "id": first.id, "number": first.number, "name": "Ana",
              "from_ms": first_in, "to_ms": first_out },
        ]),
    )
    .equals("machine.load.orders.0.number", second.number);
    opened(&f, &url(f.washer2.id))
        .await
        .equals("orders", json!([]));

    f.wait(40 * MIN);
    let dried = f.now();
    f.marked(&second, &[put_in(dry(1), &f.p.dryer)]).await;
    opened(&f, &url(f.p.washer.id))
        .await
        .equals("orders.0.to_ms", dried);

    f.wait(8 * DAY);
    let page = opened(&f, &url(f.p.washer.id)).await;
    page.equals("orders", json!([]));
    let older = format!(
        "{}?before={}",
        url(f.p.washer.id),
        date(&f, f.now() - 6 * DAY)
    );
    let page = opened(&f, &older).await;
    assert_eq!(
        column(&page, "orders", "number"),
        [second.number, first.number]
    );
}

#[laravel::test]
async fn f014_as5_2_attendants_and_other_shops_reach_no_order_on_the_web(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let of_order = format!("/orders/{}", order.id);
    for (who, own) in [(&f.p.ana, true), (&f.p.stranger, false)] {
        for path in [
            of_order.clone(),
            f.p.path("/queue"),
            f.p.path("/released-orders"),
        ] {
            let answer = app.get(&path).acting_as(who).await;
            let refused = if own || path == of_order { 403 } else { 404 };
            answer.assert_status(refused);
        }
        app.post(format!("{of_order}/steps"))
            .acting_as(who)
            .json(json!({
                "submit_key": laravel::str::random(32),
                "after": null,
                "steps": [put_in(wash(1), &f.p.washer)],
            }))
            .await
            .assert_status(403);
        app.put(format!("{of_order}/name"))
            .acting_as(who)
            .json(json!({ "submit_key": laravel::str::random(32), "name": "Ben" }))
            .await
            .assert_status(403);
    }
    assert!(entries(&order).await.is_empty());
    for path in ["/orders/", "/shops/"].map(|at| format!("{at}{}", laravel::str::uuid7())) {
        let path = path.clone()
            + if path.starts_with("/shops") {
                "/queue"
            } else {
                ""
            };
        let gone = app.get(&path).acting_as(&f.p.owner).await;
        gone.assert_status(404);
    }
}
