//! 014 US2: what each step does to an order, and what is refused.

mod f014_common;
#[path = "f017_common/meters.rs"]
mod meters;

use app::models::{Machine, MachineKind, QueueStep, SaleName};
use app::services::AuditGate;
use app::services::order_replay::{RunState, Stage};
use f014_common::f003::count;
use f014_common::*;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const WASHER: MachineKind = MachineKind::Washer;
const DRYER: MachineKind = MachineKind::Dryer;

#[laravel::test]
async fn f014_as2_3_an_order_put_in_a_washer_is_washing_in_it(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, Some("Ana")).await;
    let page = f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;

    page.equals("orders.0.stage", "washing")
        .equals("orders.0.runs.0.machine.name", "Washer 2")
        .flash("step.text", format!("{} is in Washer 2", order.number))
        .flash("step.undoes", f.last_entry(&order).await);
    let state = f.state(&order).await;
    assert_eq!(state.now.stage, Stage::Washing);
    let washing = state.now.run(run(WASHER, 1)).unwrap();
    assert_eq!(washing.machine, Some(f.washer2.id));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as2_4_a_running_washer_takes_an_order_after_the_answer(app: Application) {
    let f = floor(&app).await;
    let on = meters::metered(&app, &f.p.shop, &f.washer2, f.now()).await;
    on.starts(f.now()).await;
    f.wait(5 * MIN);
    let order = f.sell(1, 0, None).await;
    let mut step = put_in(wash(1), &f.washer2);
    f.mark(&order, &[step.clone()])
        .await
        .equals("errors._code", "machine_running");
    step["running"] = json!("in_it");
    f.marked(&order, &[step]).await;
    assert_eq!(f.stage(&order).await, Stage::Washing);
}

#[laravel::test]
async fn f014_as2_5_the_dryer_takes_it_out_of_the_washer(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let page = f.marked(&order, &[put_in(dry(1), &f.p.dryer)]).await;

    assert_eq!(f.stage(&order).await, Stage::Drying);
    page.equals("machines.2.name", "Dryer 1")
        .equals("machines.2.orders", json!([order.id]))
        .equals("machines.1.name", "Washer 2")
        .equals("machines.1.orders", json!([]));
}

#[laravel::test]
async fn f014_as2_6_taken_out_of_the_washer_waits_to_dry(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    f.marked(&order, &[on("take_out", wash(1))]).await;
    assert_eq!(f.stage(&order).await, Stage::ToDry);
}

/// Order 2 of two, with order 1 in Dryer 1.
async fn two_for_dryer_1(f: &Floor<'_>) -> (app::models::Order, app::models::Order) {
    let ben = f.sell(0, 1, Some("Ben")).await;
    let ana = f.sell(0, 1, Some("Ana")).await;
    f.marked(&ben, &[put_in(dry(1), &f.p.dryer)]).await;
    (ben, ana)
}

#[laravel::test]
async fn f014_as2_7_a_machine_with_another_order_in_it_asks_first(app: Application) {
    let f = floor(&app).await;
    let (ben, ana) = two_for_dryer_1(&f).await;
    let page = f.mark(&ana, &[put_in(dry(1), &f.p.dryer)]).await;

    let said = format!("Order {} is in Dryer 1.", ben.number);
    page.equals("errors._code", "machine_taken")
        .equals("errors.machine_id", said);
    assert_eq!(f.stage(&ana).await, Stage::ToDry);
    assert_eq!(entries(&ana).await.len(), 1, "its name alone");
    assert_eq!(f.stage(&ben).await, Stage::Drying);
}

#[laravel::test]
async fn f014_as2_7_the_other_order_was_taken_out(app: Application) {
    let f = floor(&app).await;
    let (ben, ana) = two_for_dryer_1(&f).await;
    let step = answered(put_in(dry(1), &f.p.dryer), "taken_out");
    let page = f.marked(&ana, &[step]).await;

    assert_eq!(f.stage(&ben).await, Stage::ToFold);
    assert_eq!(f.stage(&ana).await, Stage::Drying);
    page.equals("machines.2.orders", json!([ana.id]));
    let (of_ana, of_ben) = (entries(&ana).await, entries(&ben).await);
    let (put_in, taken_out) = (of_ana.last().unwrap(), of_ben.last().unwrap());
    assert_eq!(taken_out.step, QueueStep::TakeOut);
    assert_eq!(taken_out.submit_key, put_in.submit_key, "one save");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as2_7_both_are_in_it(app: Application) {
    let f = floor(&app).await;
    let (ben, ana) = two_for_dryer_1(&f).await;
    let step = answered(put_in(dry(1), &f.p.dryer), "together");
    let page = f.marked(&ana, &[step]).await;
    assert_eq!(f.stage(&ben).await, Stage::Drying);
    page.equals("machines.2.orders", json!([ben.id, ana.id]));
}

#[laravel::test]
async fn f014_as2_9_packed_is_ready(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(0, 1, None).await;
    f.marked(&order, &[put_in(dry(1), &f.p.dryer)]).await;
    f.marked(&order, &[step("packed")]).await;
    let state = f.state(&order).await;
    assert_eq!(state.now.stage, Stage::Ready);
    assert_eq!(state.now.runs[0].state, RunState::Out);
}

#[laravel::test]
async fn f014_as2_9_packed_asks_for_what_was_never_marked(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(2, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let page = f.mark(&order, &[step("packed")]).await;
    page.equals("errors._code", "runs_open");
    assert_eq!(f.stage(&order).await, Stage::ToWash);

    let machine_and_packed = [put_in(wash(2), &f.washer2), step("packed")];
    f.marked(&order, &machine_and_packed).await;
    assert_eq!(f.stage(&order).await, Stage::Ready);
    let second = f.state(&order).await.now.run(run(WASHER, 2)).cloned();
    assert_eq!(second.unwrap().machine, Some(f.washer2.id));
}

#[laravel::test]
async fn f014_as2_9_what_was_not_done_is_packed_with_its_reason(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let not_done = because(on("not_done", dry(1)), " Hung out to dry ");
    f.marked(&order, &[not_done, step("packed")]).await;
    let state = f.state(&order).await;
    assert_eq!(state.now.stage, Stage::Ready);
    let dry = state.now.run(run(DRYER, 1)).unwrap();
    assert_eq!(dry.state, RunState::NotDone);
    assert_eq!(dry.reason.as_deref(), Some("Hung out to dry"));
}

#[laravel::test]
async fn f014_as2_10_each_wash_and_dry_is_marked_with_its_own_machine(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(2, 2, None).await;
    let page = f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    page.equals("orders.0.runs.0.machine.name", "Washer 1")
        .equals("orders.0.runs.1.state", "waiting");
    f.marked(&order, &[put_in(wash(2), &f.washer2)]).await;
    f.marked(&order, &[put_in(dry(1), &f.p.dryer)]).await;
    let page = f.marked(&order, &[put_in(dry(2), &f.dryer2)]).await;
    let machines = [f.p.washer.id, f.washer2.id, f.p.dryer.id, f.dryer2.id];
    for (at, machine) in machines.into_iter().enumerate() {
        page.prop(&format!("orders.0.runs.{at}.machine.id"));
        let state = f.state(&order).await;
        assert_eq!(state.now.runs[at].machine, Some(machine));
    }
}

#[laravel::test]
async fn f014_as2_11_a_wrong_machine_is_corrected_and_both_steps_stay(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let put_in_ms = f.state(&order).await.now.runs[0].put_in;
    let moved = json!({ "step": "move", "run": wash(1), "machine_id": f.washer2.id });
    f.marked(&order, &[moved]).await;

    let state = f.state(&order).await;
    assert_eq!(state.now.runs[0].machine, Some(f.washer2.id));
    assert_eq!(state.now.runs[0].put_in, put_in_ms, "when it began stays");
    let steps: Vec<_> = state.entries.iter().map(|e| e.step).collect();
    assert_eq!(steps, [QueueStep::PutIn, QueueStep::Move]);
}

/// The refusal's code for `steps` on `order`, which must not change it.
async fn refused(f: &Floor<'_>, order: &app::models::Order, steps: &[Value]) -> Value {
    let before = count("queue_entries").await;
    let page = f.mark(order, steps).await;
    assert_eq!(count("queue_entries").await, before);
    page.prop("errors._code").cloned().unwrap_or_default()
}

#[laravel::test]
async fn f014_as2_11_steps_that_do_not_fit_are_refused(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;

    for steps in [
        put_in(wash(1), &f.p.washer),
        put_in(wash(2), &f.p.washer),
        put_in(dry(1), &f.p.dryer),
        on("take_out", wash(2)),
    ] {
        assert_eq!(refused(&f, &order, &[steps]).await, "step_not_possible");
    }
    f.marked(&order, &[step("packed")]).await;
    let late = refused(&f, &order, &[step("packed")]).await;
    assert_eq!(late, "step_not_possible");
}

#[laravel::test]
async fn f014_as2_11_a_retired_machine_or_one_of_the_other_kind_is_refused(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let elsewhere = machine(&f.p.other_shop, "Washer 9", WASHER).await;
    update!(Machine::query().filter(Machine::id.eq(f.washer2.id)) { active: false })
        .await
        .unwrap();
    for machine in [&f.washer2, &f.p.dryer, &elsewhere] {
        let page = f.mark(&order, &[put_in(wash(1), machine)]).await;
        page.has("errors.machine_id");
    }
    assert_eq!(count("queue_entries").await, 0);
}

#[laravel::test]
async fn f014_as2_9_not_done_needs_a_reason(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    for reason in ["", "   "] {
        let not_done = because(on("not_done", wash(1)), reason);
        f.mark(&order, &[not_done]).await.has("errors.reason");
    }
    let long = because(on("not_done", wash(1)), &"x".repeat(201));
    let body = json!({ "submit_key": laravel::str::random(32), "steps": [long] });
    app.post(format!("/orders/{}/steps", order.id))
        .acting_as(&f.p.owner)
        .json(&body)
        .await
        .assert_status(422);
    assert_eq!(count("queue_entries").await, 0);
}

#[laravel::test]
async fn f014_as2_11_the_last_step_is_taken_back(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let first = f.last_entry(&order).await;
    f.marked(&order, &[on("take_out", wash(1))]).await;

    let not_last = json!({ "step": "undo", "undoes": first });
    assert_eq!(refused(&f, &order, &[not_last]).await, "step_not_possible");
    f.undone(&order, None)
        .await
        .equals("errors", json!({}))
        .flash("step.undoes", json!(null));
    assert_eq!(f.stage(&order).await, Stage::Washing);
    f.undone(&order, None).await.equals("errors", json!({}));
    assert_eq!(f.stage(&order).await, Stage::ToWash);
    assert_eq!(entries(&order).await.len(), 4, "nothing is deleted");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_fr016_a_step_on_an_order_that_changed_is_refused(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let body = json!({
        "submit_key": laravel::str::random(32),
        "after": null,
        "steps": [put_in(wash(1), &f.p.washer)],
    });
    let page = f.post(&order, body).await;
    page.equals("errors._code", "order_changed")
        .equals("errors._form", "This order was just changed.")
        .equals("orders.0.runs.0.machine.name", "Washer 2");
    assert_eq!(count("queue_entries").await, 1);
}

#[laravel::test]
async fn f014_fr016_the_same_key_twice_is_one_save(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    let body = json!({
        "submit_key": laravel::str::random(32),
        "after": null,
        "steps": [put_in(wash(1), &f.washer2)],
    });
    for _ in 0..2 {
        f.post(&order, body.clone())
            .await
            .equals("errors", json!({}))
            .has_flash("step.undoes");
        f.wait(SEC);
    }
    assert_eq!(count("queue_entries").await, 1);
}

async fn rename(f: &Floor<'_>, order: &app::models::Order, name: Value) {
    f.app
        .put(format!("/orders/{}/name", order.id))
        .acting_as(&f.p.owner)
        .from(&f.p.path("/queue"))
        .json(json!({ "submit_key": laravel::str::random(32), "name": name }))
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors", json!({}));
    f.wait(SEC);
}

#[laravel::test]
async fn f014_as1_3_a_name_is_changed_and_taken_away_later(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, Some("Ana")).await;
    let name = async || {
        SaleName::find(order.sale_id)
            .await
            .unwrap()
            .map(|n| n.name.clone())
    };
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    rename(&f, &order, json!(" Mrs. Reyes ")).await;
    assert_eq!(name().await.as_deref(), Some("Mrs. Reyes"));
    rename(&f, &order, json!("")).await;
    assert_eq!(name().await, None);
    assert_eq!(f.stage(&order).await, Stage::Washing);
    let named = |e: &&app::models::QueueEntry| e.step == QueueStep::Named;
    assert_eq!(entries(&order).await.iter().filter(named).count(), 3);
    assert_history_agrees().await;
    let audit = app::models::AuditEntry::query().get().await.unwrap();
    assert!(audit.iter().all(|e| !e.data.contains("Reyes")));
}

#[laravel::test]
async fn f014_fr021_nothing_is_marked_while_the_history_check_fails(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    app.swap(AuditGate::new(false));
    let page = f.mark(&order, &[put_in(wash(1), &f.washer2)]).await;
    page.equals("errors._code", "audit_broken");
    assert_eq!(count("queue_entries").await, 0);
}

#[laravel::test]
async fn f014_fr019_steps_change_no_sale_money_shift_or_stock(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 1, None).await;
    let tables = [
        "sales",
        "sale_lines",
        "shifts",
        "stock_entries",
        "later_payments",
        "void_requests",
    ];
    let counts = async || {
        let mut all = Vec::new();
        for table in tables {
            all.push(count(table).await);
        }
        all
    };
    let (rows, sale) = (counts().await, f.sale(&order).await);
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    f.marked(&order, &[put_in(dry(1), &f.dryer2)]).await;
    f.marked(&order, &[step("packed")]).await;
    f.marked(&order, &[step("released")]).await;
    assert_eq!(counts().await, rows);
    assert_eq!(
        serde_json::to_value(f.sale(&order).await).unwrap(),
        serde_json::to_value(sale).unwrap()
    );
}

#[laravel::test]
async fn f014_fr016_an_attendant_and_another_shop_find_no_such_order(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    for (user, status) in [(&f.p.ana, 403), (&f.p.stranger, 404)] {
        app.get(f.p.path("/queue"))
            .acting_as(user)
            .await
            .assert_status(status);
        app.post(format!("/orders/{}/steps", order.id))
            .acting_as(user)
            .json(json!({ "submit_key": "k".repeat(32), "steps": [step("packed")] }))
            .await
            .assert_status(403);
    }
    assert_eq!(count("queue_entries").await, 0);
}
