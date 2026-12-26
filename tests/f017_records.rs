//! 017 US1 for the tablet: an attended step on a running machine asks, a step that waited is stored
//! (contracts/attendant-api.md kind `queue`).

mod f014_tablet;
#[path = "f017_common/meters.rs"]
mod meters;

use app::models::{Machine, MachineKind, Running};
use app::services::order_replay::{NoEffect, Outcome, Run, Stage};
use app::services::queue_view::QueueView;
use app::support::now_ms;
use f014_tablet::*;
use laravel::testing::prelude::*;
use meters::{Metered, metered};
use serde_json::{Value, json};

struct Counter {
    kit: Kit,
    token: String,
    washer2: Machine,
}

impl Counter {
    /// Ana is signed in, and has sold a wash to Ben and a wash to somebody without a name.
    async fn open(app: &Application) -> Self {
        let kit = f010::kit().await;
        f010::f003::ledger::audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
        f010::f003::open_shift(app, &kit.pos.ana, &kit.pos).await;
        let token = f010::sign_in(app, "ana").await;
        let washer2 = Machine::factory()
            .recycle(&kit.pos.shop)
            .state(|m, _| m.name("Washer 2").kind(MachineKind::Washer))
            .create()
            .await
            .unwrap();
        for _ in 0..2 {
            let mut sale = laundry(&kit, 1, 1, 1, 0);
            let fields = sale.as_object_mut().unwrap();
            fields.remove("shift");
            fields.remove("order_number");
            stored(app, &token, "sale", sale).await;
        }
        Self {
            kit,
            token,
            washer2,
        }
    }

    async fn free(&self, app: &Application) -> Metered {
        metered(app, &self.kit.pos.shop, &self.washer2, now_ms()).await
    }

    fn put_in(&self, answers: &Value) -> Value {
        let mut step = put_in("washer", 1, self.washer2.id);
        let fields = step.as_object_mut().unwrap();
        fields.extend(answers.as_object().unwrap().clone());
        step
    }

    async fn stored(&self, app: &Application, number: i64, steps: &[Value]) -> Value {
        let data = marks_now(&order(number).await, steps);
        stored(app, &self.token, "queue", data).await
    }

    async fn refused(&self, app: &Application, number: i64, steps: &[Value], code: &str) -> Value {
        let data = marks_now(&order(number).await, steps);
        refused(app, &self.token, "queue", data, code).await
    }
}

#[laravel::test]
async fn f017_fr002_the_tablet_is_told_which_machine_runs(app: Application) {
    let c = Counter::open(&app).await;
    let on = c.free(&app).await;
    on.starts(now_ms() - 20 * MINUTE).await;
    let step = c.put_in(&json!({}));
    let body = c.refused(&app, 1, &[step], "machine_running").await;
    assert_eq!(body["message"], "Washer 2 is running.");
    assert_eq!(body["errors"]["machine_id"][0], "Washer 2 is running.");
    assert_eq!(body["others"], json!([]));
    assert_eq!(order(1).await.entries.len(), 0);

    let body = c
        .stored(&app, 1, &[c.put_in(&json!({ "running": "stopped" }))])
        .await;
    assert_eq!(body["entries"][0]["step"], "put_in");
    assert_eq!(order(1).await.entries[0].running, Some(Running::Stopped));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f017_as1_5_the_tablet_is_told_whose_order_is_in_it(app: Application) {
    let c = Counter::open(&app).await;
    let on = c.free(&app).await;
    c.stored(&app, 1, &[c.put_in(&json!({}))]).await;
    on.starts(now_ms()).await;

    for said in [json!({}), json!({ "others": "taken_out" })] {
        let step = c.put_in(&said);
        let body = c.refused(&app, 2, &[step], "machine_running").await;
        assert_eq!(body["others"], json!([{ "number": 1 }]));
    }
    let half = c.put_in(&json!({ "running": "stopped" }));
    let body = c.refused(&app, 2, &[half], "machine_taken").await;
    assert_eq!(body["others"], json!([{ "number": 1 }]));

    let answers = json!({ "running": "stopped", "others": "taken_out" });
    c.stored(&app, 2, &[c.put_in(&answers)]).await;
    assert_eq!(stage(1).await, Stage::ToFold);
    assert_eq!(stage(2).await, Stage::Washing);
}

/// Of two machines in one save, the order named is the one in the machine that runs.
#[laravel::test]
async fn f017_as1_5_the_order_named_is_the_one_in_the_running_machine(app: Application) {
    let c = Counter::open(&app).await;
    c.free(&app).await.starts(now_ms() - 20 * MINUTE).await;
    let washer1 = c.kit.pos.washer.id;
    c.stored(&app, 1, &[put_in("washer", 1, washer1)]).await;
    let mut first = put_in("washer", 1, washer1);
    first["others"] = json!("together");
    let mut second = c.put_in(&json!({}));
    second["step"] = json!("move");
    let body = c
        .refused(&app, 2, &[first, second], "machine_running")
        .await;
    assert_eq!(body["others"], json!([]), "Washer 2 holds nobody's");
}

/// "Taken out" is about all of them, so the question has to name all of them.
#[laravel::test]
async fn f017_as1_5_every_order_in_the_machine_is_named(app: Application) {
    let c = Counter::open(&app).await;
    let mut sale = laundry(&c.kit, 1, 3, 2, 0);
    let fields = sale.as_object_mut().unwrap();
    fields.remove("shift");
    fields.remove("order_number");
    fields.insert("name".to_owned(), json!("Mrs. Reyes"));
    stored(&app, &c.token, "sale", sale).await;
    let on = c.free(&app).await;
    c.stored(&app, 1, &[c.put_in(&json!({}))]).await;
    // Both her washes are in it, and she is one order.
    let mut both = [
        c.put_in(&json!({ "others": "together" })),
        c.put_in(&json!({})),
    ];
    both[1]["run"]["no"] = json!(2);
    both[1]["others"] = json!("together");
    c.stored(&app, 3, &both).await;

    let others = json!([{ "number": 1 }, { "number": 3, "name": "Mrs. Reyes" }]);
    let body = c
        .refused(&app, 2, &[c.put_in(&json!({}))], "machine_taken")
        .await;
    assert_eq!(body["others"], others);
    assert!(!body["message"].as_str().unwrap().contains("Reyes"));
    on.starts(now_ms()).await;
    let body = c
        .refused(&app, 2, &[c.put_in(&json!({}))], "machine_running")
        .await;
    assert_eq!(body["others"], others);
}

#[laravel::test]
async fn f017_fr003_only_a_load_takes_an_answer(app: Application) {
    let c = Counter::open(&app).await;
    let mut out = take_out("washer", 1);
    out["running"] = json!("in_it");
    let data = marks_now(&order(1).await, &[out]);
    let answer = f010::record(&app, &c.token, "queue", data).await;
    answer.assert_status(422);
    assert_eq!(answer.json()["code"], "invalid");
    assert_eq!(order(1).await.entries.len(), 0);
}

#[laravel::test]
async fn f017_fr007_a_step_that_waited_is_stored_with_and_without_an_answer(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let washer = &kit.pos.washer;
    let on = metered(&app, &kit.pos.shop, washer, from).await;
    on.starts(from).await;
    let at = |minute: i64| from + minute * MINUTE;
    let mut answered = put_in("washer", 1, washer.id);
    answered["running"] = json!("in_it");
    let records = [
        ana.record(1, "shift_open", at(0), opening()),
        ana.record(2, "sale", at(1), laundry(&kit, 1, 1, 1, 0)),
        ana.record(3, "sale", at(2), laundry(&kit, 1, 2, 1, 0)),
        ana.record(
            4,
            "queue",
            at(3),
            marks(2, &[put_in("washer", 1, washer.id)]),
        ),
        ana.record(5, "queue", at(4), marks(3, &[answered])),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 5]);
    assert_eq!(order(1).await.entries[0].running, None);
    assert_eq!(order(2).await.entries[0].running, Some(Running::InIt));
    assert_history_agrees().await;
}

/// Until `old_run_until_ms` the app shows no `Running` for the order.
#[laravel::test]
async fn f017_as1_6_the_tablet_reads_until_when_the_old_run_may_show(app: Application) {
    let c = Counter::open(&app).await;
    let on = c.free(&app).await;
    let old = now_ms() - 20 * MINUTE;
    on.starts(old).await;
    let step = c.put_in(&json!({ "running": "stopped" }));
    let marked = c.stored(&app, 1, &[step]).await;
    let put_in_ms = order(1).await.entries[0].ts_ms;
    let load = json!({
        "run": { "kind": "washer", "no": 1 }, "id": c.washer2.id,
        "state": "running", "since_ms": old, "again": false,
        "old_run_until_ms": put_in_ms + 10 * MINUTE,
    });
    assert_eq!(marked["entries"][0]["running"], "stopped");
    assert_eq!(marked["machines"], json!([load]));

    on.ends(old, put_in_ms - MINUTE).await;
    let queue = f010::api_get(&app, "/queue", &c.token).await.json();
    let load = &queue["orders"][0]["machines"][0];
    assert_eq!(load.get("old_run_until_ms"), None, "{load}");
}

/// Taken back too late: another step came between, so what was said when it went in still stands.
#[laravel::test]
async fn f017_as1_6_an_undo_that_did_nothing_takes_no_answer_back(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let washer = &kit.pos.washer;
    let on = metered(&app, &kit.pos.shop, washer, from).await;
    on.starts(from).await;
    let at = |minute: i64| from + minute * MINUTE;
    let mut stopped = put_in("washer", 1, washer.id);
    stopped["running"] = json!("stopped");
    let washer2 = Machine::factory().recycle(&kit.pos.shop);
    let washer2 = washer2.state(|m, _| m.name("Washer 2").kind(MachineKind::Washer));
    let other = put_in("washer", 2, washer2.create().await.unwrap().id);
    let undo = json!({ "step": "undo", "undoes": { "key": key(3) } });
    let records = [
        ana.record(1, "shift_open", at(0), opening()),
        ana.record(2, "sale", at(1), laundry(&kit, 1, 1, 2, 0)),
        ana.record(3, "queue", at(3), marks(2, &[stopped])),
        ana.record(4, "queue", at(4), marks(2, &[other])),
        ana.record(5, "queue", at(5), marks(2, &[undo])),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 5]);
    let order = order(1).await;
    let undone = order.now.outcome(order.entries[2].id);
    assert_eq!(undone, Some(Outcome::NoEffect(NoEffect::NotLast)));

    let load = Run {
        kind: MachineKind::Washer,
        no: 1,
    };
    let queue = QueueView::of(kit.pos.shop.id).await.unwrap();
    let until = at(3) + 10 * MINUTE;
    assert_eq!(queue.old_run_until_ms(order.order.id, load), Some(until));
    on.ends(from, at(4)).await;
    on.starts(at(12)).await;
    let queue = QueueView::of(kit.pos.shop.id).await.unwrap();
    assert_eq!(queue.finished_ms(order.order.id, load), None);
    assert!(!queue.started_again(order.order.id, load));
}

/// Two answers of the same moment: the one that came last is the last word.
#[laravel::test]
async fn f017_as1_6_answers_of_one_moment_count_as_they_came(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let washer = &kit.pos.washer;
    let on = metered(&app, &kit.pos.shop, washer, from).await;
    on.starts(from).await;
    let at = |minute: i64| from + minute * MINUTE;
    let answer = |running: &str| {
        let mut step = put_in("washer", 1, washer.id);
        step["running"] = json!(running);
        step
    };
    let sold = [
        ana.record(1, "shift_open", at(0), opening()),
        ana.record(2, "sale", at(1), laundry(&kit, 1, 1, 1, 0)),
        ana.record(3, "sale", at(2), laundry(&kit, 1, 2, 1, 0)),
    ];
    assert_eq!(outcomes(&app, &sold).await, ["stored"; 3]);
    // The order that was sold last answered first.
    for (seq, sale, running) in [(4, 3, "stopped"), (5, 2, "in_it")] {
        let step = ana.record(seq, "queue", at(20), marks(sale, &[answer(running)]));
        assert_eq!(outcomes(&app, &[step]).await, ["stored"]);
        app.travel(1.seconds());
    }
    let ended = at(18);
    on.ends(from, ended).await;

    let run = order(1).await.now.runs[0].run;
    let queue = QueueView::of(kit.pos.shop.id).await.unwrap();
    let finished = async |number| queue.finished_ms(order(number).await.order.id, run);
    assert_eq!(finished(1).await, Some(ended));
    assert_eq!(finished(2).await, None);
}

/// The second wash went in while the machine ran once more after the first one.
#[laravel::test]
async fn f017_as1_6_the_tablet_reads_what_the_machine_did_for_each_load(app: Application) {
    let c = Counter::open(&app).await;
    let mut sale = laundry(&c.kit, 1, 1, 2, 0);
    let fields = sale.as_object_mut().unwrap();
    fields.remove("shift");
    fields.remove("order_number");
    stored(&app, &c.token, "sale", sale).await;
    let on = c.free(&app).await;
    let wash = |no, answers: Value| {
        let mut step = c.put_in(&answers);
        step["run"]["no"] = json!(no);
        step
    };
    c.stored(&app, 3, &[wash(1, json!({}))]).await;
    let first = now_ms();
    on.starts(first).await;
    app.travel(40.minutes());
    on.ends(first, now_ms()).await;
    app.travel(5.minutes());
    let again = now_ms();
    on.starts(again).await;
    app.travel(1.minutes());
    let marked = c
        .stored(&app, 3, &[wash(2, json!({ "running": "in_it" }))])
        .await;
    let load = |no: i64, started_again: bool| {
        json!({
            "run": { "kind": "washer", "no": no }, "id": c.washer2.id,
            "state": "running", "since_ms": again, "again": started_again,
        })
    };
    assert_eq!(marked["machines"], json!([load(1, true), load(2, false)]));
}
