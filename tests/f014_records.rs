//! 014 US6: the steps that a tablet marks on an order, online and kept until it has a connection
//! (contracts/attendant-api.md kind `queue`).

mod f014_tablet;

use app::models::{HeldName, Machine, OrderName, PhoneRecord, QueueEntry, QueueStep};
use app::services::order_replay::Stage;
use f014_tablet::f010::f003::voids;
use f014_tablet::f013::{SECOND_TOKEN, outcomes_from, send};
use f014_tablet::*;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The kit with an open shift of ana, who is signed in: online, one order of a wash and a dry.
async fn online(app: &Application) -> (Kit, String) {
    let (kit, token) = shift(app).await;
    sell(app, &token, &kit, 1, 1).await;
    (kit, token)
}

async fn shift(app: &Application) -> (Kit, String) {
    let kit = f010::kit().await;
    f010::f003::ledger::audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    f010::f003::open_shift(app, &kit.pos.ana, &kit.pos).await;
    let token = f010::sign_in(app, "ana").await;
    (kit, token)
}

async fn sell(app: &Application, token: &str, kit: &Kit, washes: i64, dries: i64) -> Value {
    let mut sale = laundry(kit, 1, 1, washes, dries);
    let fields = sale.as_object_mut().unwrap();
    fields.remove("shift");
    fields.remove("order_number");
    stored(app, token, "sale", sale).await
}

async fn mark(app: &Application, token: &str, number: i64, steps: &[Value]) -> Value {
    let data = marks_now(&order(number).await, steps);
    stored(app, token, "queue", data).await
}

async fn turned_down(
    app: &Application,
    token: &str,
    number: i64,
    steps: &[Value],
    code: &str,
) -> Value {
    let data = marks_now(&order(number).await, steps);
    refused(app, token, "queue", data, code).await
}

/// Ana's shift and one order of `washes` and `dries` for number 1, both made without a connection.
async fn offline(app: &Application, washes: i64, dries: i64) -> (Kit, Signed, i64) {
    let (kit, ana, from) = hour(app).await;
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, laundry(&kit, 1, 1, washes, dries)),
    ];
    assert_eq!(outcomes(app, &sold).await, ["stored", "stored"]);
    (kit, ana, from + 2 * MINUTE)
}

#[laravel::test]
async fn f014_as6_1_every_step_is_kept_and_stored_once_in_the_order_made(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let washer = kit.pos.washer.id;
    let dryer = kit.pos.dryer.id;
    let at = |minute: i64| from + minute * MINUTE;
    let records = [
        ana.record(1, "shift_open", at(0), opening()),
        ana.record(2, "sale", at(1), laundry(&kit, 1, 1, 1, 1)),
        ana.record(3, "queue", at(2), marks(2, &[put_in("washer", 1, washer)])),
        ana.record(4, "queue", at(3), marks(2, &[put_in("dryer", 1, dryer)])),
        ana.record(
            5,
            "queue",
            at(4),
            marks(2, &[take_out("dryer", 1), step("packed")]),
        ),
        ana.record(6, "queue", at(5), marks(2, &[step("released")])),
    ];
    // The connection failed after the first answer; the app sends all of it again.
    for _ in 0..2 {
        assert_eq!(outcomes(&app, &records).await, ["stored"; 6]);
    }
    let order = order(1).await;
    assert_eq!(order.now.stage, Stage::Released);
    let steps: Vec<_> = order.entries.iter().map(|e| (e.step, e.ts_ms)).collect();
    assert_eq!(
        steps,
        [
            (QueueStep::PutIn, at(2)),
            (QueueStep::PutIn, at(3)),
            (QueueStep::TakeOut, at(4)),
            (QueueStep::Packed, at(4)),
            (QueueStep::Released, at(5)),
        ]
    );
    assert_eq!(effects(1).await, (5, 0));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_step_answers_with_the_order_as_it_is(app: Application) {
    let (kit, token) = online(&app).await;
    let put = put_in("washer", 1, kit.pos.washer.id);
    let body = mark(&app, &token, 1, &[put]).await;
    assert_eq!(body["number"], 1);
    assert_eq!(body["entries"][0]["step"], "put_in");
    assert_eq!(body["machines"][0]["id"], json!(kit.pos.washer.id));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_step_marked_from_an_old_list_is_refused_with_the_order(app: Application) {
    let (kit, token) = online(&app).await;
    let old = marks_now(&order(1).await, &[step("packed")]);
    mark(&app, &token, 1, &[put_in("washer", 1, kit.pos.washer.id)]).await;
    let body = refused(&app, &token, "queue", old, "order_changed").await;
    assert_eq!(body["order"]["number"], 1);
    assert_eq!(body["order"]["entries"].as_array().unwrap().len(), 1);
    assert_eq!(QueueEntry::query().count().await.unwrap(), 1);
}

#[laravel::test]
async fn f014_as6_1_a_machine_with_another_order_asks_first(app: Application) {
    let (kit, token) = online(&app).await;
    let washer = kit.pos.washer.id;
    let mut second = laundry(&kit, 1, 1, 1, 0);
    let fields = second.as_object_mut().unwrap();
    fields.remove("shift");
    fields.remove("order_number");
    fields.insert("name".to_owned(), json!("Mrs. Reyes"));
    stored(&app, &token, "sale", second).await;
    mark(&app, &token, 2, &[put_in("washer", 1, washer)]).await;

    let mut put = put_in("washer", 1, washer);
    let body = turned_down(&app, &token, 1, &[put.clone()], "machine_taken").await;
    assert_eq!(
        body["others"],
        json!([{ "number": 2, "name": "Mrs. Reyes" }])
    );
    assert!(!body["message"].as_str().unwrap().contains("Reyes"));

    put["others"] = json!("taken_out");
    mark(&app, &token, 1, &[put]).await;
    assert_eq!(stage(2).await, Stage::ToFold);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_waited_load_does_not_ask_about_the_other_order(app: Application) {
    let (kit, ana, from) = offline(&app, 1, 0).await;
    let washer = kit.pos.washer.id;
    let records = [
        ana.record(3, "sale", from, laundry(&kit, 1, 2, 1, 0)),
        ana.record(
            4,
            "queue",
            from + MINUTE,
            marks(2, &[put_in("washer", 1, washer)]),
        ),
        ana.record(
            5,
            "queue",
            from + 2 * MINUTE,
            marks(3, &[put_in("washer", 1, washer)]),
        ),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 3]);
    assert_eq!(stage(1).await, Stage::Washing);
    assert_eq!(stage(2).await, Stage::Washing);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_step_that_does_not_fit_is_refused_online(app: Application) {
    let (_kit, token) = online(&app).await;
    let body = turned_down(
        &app,
        &token,
        1,
        &[take_out("washer", 1)],
        "step_not_possible",
    )
    .await;
    assert_eq!(body["order"]["number"], 1);
    let body = turned_down(&app, &token, 1, &[step("packed")], "runs_open").await;
    assert_eq!(
        body["runs"],
        json!([{ "kind": "washer", "no": 1 }, { "kind": "dryer", "no": 1 }])
    );
    let body = turned_down(&app, &token, 1, &[step("released")], "reason_needed").await;
    assert_eq!(body["runs"].as_array().unwrap().len(), 2);
    assert_eq!(QueueEntry::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f014_as6_1_a_step_that_did_not_fit_is_stored_without_effect(app: Application) {
    let (_kit, ana, from) = offline(&app, 1, 0).await;
    let records = [
        ana.record(3, "queue", from, marks(2, &[take_out("washer", 1)])),
        ana.record(4, "queue", from + MINUTE, marks(2, &[step("packed")])),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 2]);
    assert_eq!(effects(1).await, (0, 2));
    assert_eq!(stage(1).await, Stage::ToWash);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_an_early_release_made_offline_gets_its_reason(app: Application) {
    let (_kit, ana, from) = offline(&app, 1, 0).await;
    let release = [ana.record(3, "queue", from, marks(2, &[step("released")]))];
    assert_eq!(outcomes(&app, &release).await, ["stored"]);
    let order = order(1).await;
    assert_eq!(order.now.stage, Stage::Released);
    let reason = order.entries[0].reason.as_deref();
    assert_eq!(reason, Some("Released while offline"));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_second_release_is_told_when_and_by_whom(app: Application) {
    let (_kit, token) = online(&app).await;
    let early = because("released", "She wants it wet");
    mark(&app, &token, 1, &[early]).await;
    let again = [step("released")];
    let body = turned_down(&app, &token, 1, &again, "already_released").await;
    assert_eq!(body["released"]["by"], "ana");
    assert_eq!(
        body["released"]["ts_ms"],
        order(1).await.release().unwrap().ts_ms
    );
}

#[laravel::test]
async fn f014_as6_1_a_second_release_from_an_offline_tablet_has_no_effect(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let records = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, laundry(&kit, 1, 1, 1, 0)),
        ana.record(3, "queue", from + 5 * MINUTE, marks(2, &[step("released")])),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 3]);
    let id = order(1).await.order.id;
    let data = json!({ "order": { "id": id }, "steps": [step("released")] });
    let late = [ben.record(51, "queue", from + 6 * MINUTE, data)];
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &late).await, ["stored"]);
    assert_eq!(effects(1).await, (1, 1));
    assert_eq!(order(1).await.release().unwrap().user_id, ana.user);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_what_nobody_knows_is_refused_or_held(app: Application) {
    let (kit, ana, from) = offline(&app, 1, 0).await;
    let put = |run, machine| marks(2, &[put_in("washer", run, machine)]);
    let records = [
        ana.record(
            3,
            "queue",
            from,
            json!({ "order": { "id": laravel::str::uuid7() }, "steps": [step("packed")] }),
        ),
        ana.record(4, "queue", from, put(1, laravel::str::uuid7())),
        ana.record(5, "queue", from, put(1, kit.pos.dryer.id)),
        ana.record(6, "queue", from, put(2, kit.pos.washer.id)),
    ];
    assert_eq!(outcomes(&app, &records).await, ["cannot_store"; 4]);

    let state = order(1).await;
    let online = async |step: Value, code: &str| {
        let data = marks_now(&state, &[step]);
        refused(&app, &ana.token, "queue", data, code).await;
    };
    online(put_in("washer", 1, laravel::str::uuid7()), "invalid").await;
    online(put_in("washer", 1, kit.pos.dryer.id), "invalid").await;
    online(put_in("washer", 2, kit.pos.washer.id), "step_not_possible").await;
    let unknown = json!({ "order": { "id": laravel::str::uuid7() }, "steps": [step("packed")] });
    refused(&app, &ana.token, "queue", unknown, "not_found").await;
}

#[laravel::test]
async fn f014_as6_1_a_machine_no_longer_used_is_refused_online_and_kept_when_it_waited(
    app: Application,
) {
    let (kit, ana, from) = offline(&app, 1, 0).await;
    let mut washer = Machine::find_or_fail(kit.pos.washer.id).await.unwrap();
    update!(washer { active: false }).await.unwrap();
    let put = [put_in("washer", 1, washer.id)];
    let online = marks_now(&order(1).await, &put);
    refused(&app, &ana.token, "queue", online, "invalid").await;
    let waited = [ana.record(3, "queue", from, marks(2, &put))];
    assert_eq!(outcomes(&app, &waited).await, ["stored"]);
    assert_eq!(stage(1).await, Stage::Washing);
}

#[laravel::test]
async fn f014_as6_1_the_name_travels_beside_the_record(app: Application) {
    let (_kit, ana, from) = offline(&app, 1, 0).await;
    let mut named = ana.record(3, "queue", from, marks(2, &[step("named")]));
    named["name"] = json!("Mrs. Reyes");
    assert_eq!(outcomes(&app, &[named]).await, ["stored"]);
    let id = order(1).await.order.id;
    let name = OrderName::find(id).await.unwrap().unwrap();
    assert_eq!(name.name, "Mrs. Reyes");
    let records = PhoneRecord::query().get().await.unwrap();
    assert!(records.iter().all(|r| !r.payload.contains("Reyes")));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_step_can_be_undone_before_its_id_is_known(app: Application) {
    let (kit, ana, from) = offline(&app, 1, 0).await;
    let undo = json!({ "step": "undo", "undoes": { "key": key(3) } });
    let records = [
        ana.record(
            3,
            "queue",
            from,
            marks(2, &[put_in("washer", 1, kit.pos.washer.id)]),
        ),
        ana.record(4, "queue", from + MINUTE, marks(2, &[undo])),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 2]);
    assert_eq!(stage(1).await, Stage::ToWash);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_3_two_tablets_give_different_numbers(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let anas = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, laundry(&kit, 1, 1, 1, 0)),
    ];
    let bens = [
        ben.record(51, "shift_open", from, opening()),
        ben.record(52, "sale", from + MINUTE, laundry(&kit, 51, 201, 1, 0)),
    ];
    assert_eq!(outcomes(&app, &anas).await, ["stored"; 2]);
    assert_eq!(
        outcomes_from(&app, SECOND_TOKEN, &bens).await,
        ["stored"; 2]
    );
    assert_eq!(order(1).await.sale.phone_id, Some(kit.phone.id));
    assert_eq!(order(201).await.sale.submit_key, key(52));
    // A number of the other tablet is not this tablet's to give.
    let taken = [ana.record(3, "sale", from + 2 * MINUTE, laundry(&kit, 1, 202, 1, 0))];
    assert_eq!(outcomes(&app, &taken).await, ["cannot_store"]);
    assert_history_agrees().await;
}

/// Both tablets put wash 1 of order 1 in: ana at +5 in Washer 1, ben at +7 in Washer 2.
async fn put_in_twice(app: &Application, ben_first: bool) -> Kit {
    let (kit, ana, ben, from) = hour_of_two(app, "ben").await;
    let second = Machine::factory()
        .recycle(&kit.pos.shop)
        .state(|m, _| m.name("Washer 2"))
        .create()
        .await
        .unwrap();
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, laundry(&kit, 1, 1, 1, 0)),
    ];
    assert_eq!(outcomes(app, &sold).await, ["stored"; 2]);
    let id = order(1).await.order.id;
    let anas = [ana.record(
        3,
        "queue",
        from + 5 * MINUTE,
        marks(2, &[put_in("washer", 1, kit.pos.washer.id)]),
    )];
    let bens = [ben.record(
        51,
        "queue",
        from + 7 * MINUTE,
        json!({ "order": { "id": id }, "steps": [put_in("washer", 1, second.id)] }),
    )];
    if ben_first {
        let first = outcomes_from(app, SECOND_TOKEN, &bens).await;
        assert_eq!(first, ["stored"]);
        assert_eq!(outcomes(app, &anas).await, ["stored"]);
    } else {
        assert_eq!(outcomes(app, &anas).await, ["stored"]);
        let second = outcomes_from(app, SECOND_TOKEN, &bens).await;
        assert_eq!(second, ["stored"]);
    }
    kit
}

async fn the_first_made_counts(app: &Application, kit: &Kit) {
    let state = order(1).await;
    assert_eq!(state.now.runs[0].machine, Some(kit.pos.washer.id));
    assert_eq!(effects(1).await, (1, 1));
    let page = owner_page(app, kit, "queue").await;
    page.assert_inertia()
        .has_count("to_check", 1)
        .equals("to_check.0.number", 1)
        .equals("to_check.0.what", "put_in_twice")
        .equals("to_check.0.machine", "Washer 1")
        .equals("to_check.0.by", "ana");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_4_of_two_tablets_the_first_mark_counts(app: Application) {
    let kit = put_in_twice(&app, false).await;
    the_first_made_counts(&app, &kit).await;
}

#[laravel::test]
async fn f014_as6_4_the_first_mark_counts_when_it_arrives_last(app: Application) {
    let kit = put_in_twice(&app, true).await;
    the_first_made_counts(&app, &kit).await;
}

#[laravel::test]
async fn f014_as6_5_a_late_step_takes_the_place_of_its_time(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, laundry(&kit, 1, 1, 1, 1)),
    ];
    assert_eq!(outcomes(&app, &sold).await, ["stored"; 2]);
    let id = order(1).await.order.id;
    // Ben's dry arrives before the wash that ana put in first.
    let dry = json!({
        "order": { "id": id },
        "steps": [put_in("dryer", 1, kit.pos.dryer.id)],
    });
    let bens = [ben.record(51, "queue", from + 9 * MINUTE, dry)];
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &bens).await, ["stored"]);
    let wash = marks(2, &[put_in("washer", 1, kit.pos.washer.id)]);
    let anas = [ana.record(3, "queue", from + 2 * MINUTE, wash)];
    assert_eq!(outcomes(&app, &anas).await, ["stored"]);
    let state = order(1).await;
    assert_eq!(state.now.stage, Stage::Drying);
    assert_eq!(state.entries[0].ts_ms, from + 2 * MINUTE);
    assert_eq!(effects(1).await, (2, 0));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_fr016_a_release_of_an_unpaid_order_is_refused_online_and_held_when_it_waited(
    app: Application,
) {
    let (kit, ana, from) = hour(&app).await;
    let sold = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
    ];
    assert_eq!(outcomes(&app, &sold).await, ["stored"; 2]);
    let early = because("released", "She is in a hurry");
    let online = marks_now(&order(1).await, &[early]);
    let body = refused(&app, &ana.token, "queue", online, "not_paid").await;
    assert_eq!(body["owed_minor"], 6_000);

    let waited = [ana.record(3, "queue", from + 2 * MINUTE, marks(2, &[step("released")]))];
    assert_eq!(outcomes(&app, &waited).await, ["not_paid"]);
    assert_eq!(stage(1).await, Stage::ToWash);

    let page = owner_page(&app, &kit, "held-records").await;
    page.assert_inertia()
        .equals("open.0.content.type", "queue")
        .equals("open.0.content.order.number", 1)
        .equals("open.0.content.steps.0.step", "released");
    accept(&app, &kit, 3).await;
    let released = order(1).await;
    let release = released.release().unwrap();
    assert_eq!(release.reason.as_deref(), Some("She pays on Friday"));
    assert_eq!(release.user_id, ana.user);
    assert_eq!(released.owed_minor, Some(6_000));
    assert_history_agrees().await;
}

async fn accept(app: &Application, kit: &Kit, seq: i64) {
    let record = PhoneRecord::query().filter(PhoneRecord::record_key.eq(key(seq)));
    let id = record.first_or_fail().await.unwrap().id;
    app.post(format!("/held-records/{id}/decision"))
        .acting_as(&kit.pos.owner)
        .form([("outcome", "accept"), ("reason", "She pays on Friday")])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn f014_as6_1_a_step_of_a_held_sale_waits_for_it(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut wrong = laundry(&kit, 1, 1, 1, 0);
    wrong["lines"][0]["shown_minor"] = json!(6_100);
    let mut named = ana.record(4, "queue", from + 3 * MINUTE, marks(2, &[step("named")]));
    named["name"] = json!("Mrs. Reyes");
    let put = marks(2, &[put_in("washer", 1, kit.pos.washer.id)]);
    let records = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, wrong),
        ana.record(3, "queue", from + 2 * MINUTE, put),
        named,
    ];
    let held = "waits_for_held";
    assert_eq!(
        outcomes(&app, &records).await,
        ["stored", "unknown_price", held, held]
    );
    assert_eq!(HeldName::query().count().await.unwrap(), 1);

    let page = owner_page(&app, &kit, "held-records").await;
    page.assert_inertia()
        .equals("open.1.content.order", Value::Null)
        .equals("open.1.content.steps.0.machine", "Washer 1")
        .equals("open.2.content.name", "Mrs. Reyes");
    let sale = PhoneRecord::query().filter(PhoneRecord::record_key.eq(key(2)));
    let sale = sale.first_or_fail().await.unwrap().id;
    app.post(format!("/held-records/{sale}/decision"))
        .acting_as(&kit.pos.owner)
        .form([
            ("outcome", "accept"),
            ("reason", "Old price list"),
            ("anyway", "true"),
            ("with_waiting", "true"),
        ])
        .await
        .assert_redirect();
    let order = order(1).await;
    assert_eq!(order.now.stage, Stage::Washing);
    let name = OrderName::find(order.order.id).await.unwrap();
    assert_eq!(name.unwrap().name, "Mrs. Reyes");
    assert_eq!(HeldName::query().count().await.unwrap(), 0);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f014_as6_1_a_put_in_brings_back_an_order_that_a_void_took_away(app: Application) {
    let (kit, ana, from) = offline(&app, 1, 0).await;
    let sale = order(1).await.sale;
    let ask_void = json!({ "sale": { "key": key(2) }, "reason": "She went home" });
    stored(&app, &ana.token, "void_request", ask_void).await;
    let asked = voids::latest_request(&sale).await;
    voids::decide(&app, &kit.pos, &asked, "approve", "").await;
    let online = marks_now(&order(1).await, &[step("packed")]);
    let body = refused(&app, &ana.token, "queue", online, "step_not_possible").await;
    assert_eq!(body["order"]["void"], "voided");

    let put = marks(2, &[put_in("washer", 1, kit.pos.washer.id)]);
    let late = [ana.record(3, "queue", from, put)];
    let answer = send(&app, &late).await.json();
    assert_eq!(answer["results"][0]["body"]["void"], "voided", "{answer}");
    assert_eq!(stage(1).await, Stage::Washing);
    assert_history_agrees().await;
}
