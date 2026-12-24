//! 013 contracts/device-records.md `POST /records`: the one address a tablet writes to, asked by an
//! attendant or sent after waiting.

mod f013_common;

use app::models::{
    HeldReason, PhoneRecord, PhoneSession, RecordOutcome, Sale, Shift, StockEntry, VoidRequest,
};
use app::services::{AuditGate, phone_ledger};
use app::support::now_ms;
use f013_common::f010::{APP, Kit, PHONE_TOKEN, api_get, kit};
use f013_common::{Signed, ask, key, only, send, sign_in};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

const MINUTE: i64 = 60_000;

/// One of every kind of item, 39,000 in all.
fn sale(kit: &Kit, shift: Value) -> Value {
    let p = &kit.pos;
    json!({
        "shift": shift,
        "payment": "cash",
        "gcash_ref": null,
        "lines": [
            { "item_id": p.wash.id, "quantity": 1, "machine_id": p.washer.id, "shown_minor": 6_000 },
            { "item_id": p.dry.id, "quantity": 1, "machine_id": p.dryer.id, "shown_minor": 5_000 },
            { "item_id": kit.product.id, "quantity": 2, "machine_id": null, "shown_minor": 1_500 },
            { "item_id": kit.service.id, "quantity": 1, "machine_id": null, "shown_minor": 25_000 },
        ],
    })
}

fn stock_in(kit: &Kit, units: i64) -> Value {
    json!({ "type": "stock_in", "lines": [{ "item_id": kit.product.id, "quantity": units }] })
}

fn opening() -> Value {
    json!({ "opening_float_minor": 50_000 })
}

/// A whole day of `ana`, 1 to 5, made a minute apart from `from`; each names what an earlier one
/// made by its key.
fn day(kit: &Kit, ana: &Signed, from: i64) -> Vec<Value> {
    let shift = json!({ "key": key(1) });
    [
        ("shift_open", opening()),
        ("sale", sale(kit, shift.clone())),
        (
            "void_request",
            json!({ "sale": { "key": key(2) }, "reason": "Wrong washer" }),
        ),
        ("stock", stock_in(kit, 10)),
        (
            "shift_close",
            json!({ "shift": shift, "counted_minor": 89_000 }),
        ),
    ]
    .into_iter()
    .zip(0..)
    .map(|((kind, data), i)| ana.record(i + 1, kind, from + i * MINUTE, data))
    .collect()
}

async fn nothing_stored(kit: &Kit) {
    assert_eq!(PhoneRecord::query().count().await.unwrap(), 0);
    assert_eq!(Sale::query().count().await.unwrap(), 0);
    assert_eq!(VoidRequest::query().count().await.unwrap(), 0);
    let opening_only = StockEntry::query()
        .filter(StockEntry::shop_id.eq(kit.pos.shop.id))
        .count()
        .await
        .unwrap();
    assert_eq!(opening_only, 1);
}

async fn records() -> Vec<PhoneRecord> {
    PhoneRecord::query()
        .order_by(PhoneRecord::seq)
        .get()
        .await
        .unwrap()
}

async fn intact() {
    assert_eq!(phone_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f013_records_each_kind_asked_gives_the_010_body(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let before = now_ms();
    // The tablet's time is not used when the server is there to tell it.
    let old = 1_000;

    let record = ana.record(1, "shift_open", old, opening());
    let answer = ask(&app, &ana.token, &record).await;
    answer.assert_json_path("through", json!(1));
    let shift = only(&answer, "stored");
    assert_eq!(shift["float_minor"], 50_000);
    assert_eq!(shift["opened_by"]["name"], "ana");
    assert_eq!(shift["key"], json!(key(1)));

    let record = ana.record(2, "sale", old, sale(&kit, json!({ "id": shift["id"] })));
    let sold = only(&ask(&app, &ana.token, &record).await, "stored");
    assert_eq!(sold["total_minor"], 39_000);
    assert_eq!(sold["state"], "recorded");
    assert_eq!(sold["on_hand"][kit.product.id.to_string()], 22);

    let data = json!({ "sale": { "id": sold["id"] }, "reason": " Wrong washer " });
    let record = ana.record(3, "void_request", old, data);
    let void = only(&ask(&app, &ana.token, &record).await, "stored");
    assert_eq!(void["sale_id"], sold["id"]);
    assert_eq!(void["reason"], "Wrong washer");

    let record = ana.record(4, "stock", old, stock_in(&kit, 10));
    let stock = only(&ask(&app, &ana.token, &record).await, "stored");
    assert_eq!(stock["entries"][0]["delta"], 10);
    assert_eq!(stock["on_hand"][kit.product.id.to_string()], 32);

    let data = json!({ "shift": { "key": key(1) }, "counted_minor": 89_000 });
    let record = ana.record(5, "shift_close", old, data);
    let answer = ask(&app, &ana.token, &record).await;
    answer.assert_json_path("through", json!(5));
    let closed = only(&answer, "stored");
    assert_eq!(closed["summary"]["expected_minor"], 89_000);
    assert_eq!(closed["summary"]["pending_voids"], json!([sold["id"]]));
    assert_eq!(closed["shift"]["counted_minor"], 89_000);

    for row in records().await {
        assert_eq!(row.made_ms, row.arrived_ms);
        assert!(row.made_ms >= before && row.time_certain);
        assert_eq!(row.phone_id, kit.phone.id);
        assert_eq!(row.user_id, Some(ana.user));
    }
    intact().await;
    // Closing is the attendant's last act on the tablet.
    let me = api_get(&app, "/me", &ana.token).await;
    me.assert_status(401);
    me.assert_json_path("code", json!("shift_closed"));
}

#[laravel::test]
async fn f013_records_a_refusal_when_asked_stores_nothing(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let now = now_ms();

    let early = ana.record(1, "sale", now, sale(&kit, json!({ "key": key(9) })));
    let answer = ask(&app, &ana.token, &early).await;
    answer.assert_json_path("through", json!(0));
    assert_eq!(only(&answer, "refused")["code"], "no_open_shift");
    let early = ana.record(
        1,
        "shift_close",
        now,
        json!({ "shift": { "key": key(9) }, "counted_minor": 0 }),
    );
    let refused = only(&ask(&app, &ana.token, &early).await, "refused");
    assert_eq!(refused["code"], "no_open_shift");
    let early = ana.record(
        1,
        "void_request",
        now,
        json!({ "sale": { "key": key(9) }, "reason": "Wrong" }),
    );
    let refused = only(&ask(&app, &ana.token, &early).await, "refused");
    assert_eq!(refused["code"], "not_found");
    let machine_as_stock = json!({
        "type": "stock_in", "lines": [{ "item_id": kit.pos.wash.id, "quantity": 1 }],
    });
    let bad = ana.record(1, "stock", now, machine_as_stock);
    let refused = only(&ask(&app, &ana.token, &bad).await, "refused");
    assert_eq!(refused["code"], "invalid");
    assert_eq!(
        refused["errors"]["entries"][0],
        "Pick a product of this shop."
    );
    nothing_stored(&kit).await;

    // The number is free again.
    let open = ana.record(1, "shift_open", now, opening());
    only(&ask(&app, &ana.token, &open).await, "stored");
    let second = ana.record(2, "shift_open", now, opening());
    let refused = only(&ask(&app, &ana.token, &second).await, "refused");
    assert_eq!(refused["code"], "shift_open");

    let mut stale = sale(&kit, json!({ "key": key(1) }));
    stale["lines"][0]["shown_minor"] = json!(5_500);
    let stale = ana.record(2, "sale", now, stale);
    let refused = only(&ask(&app, &ana.token, &stale).await, "refused");
    assert_eq!(refused["code"], "price_changed");
    assert_eq!(records().await.len(), 1);
    assert_eq!(Sale::query().count().await.unwrap(), 0);
    intact().await;
}

#[laravel::test]
async fn f013_records_each_kind_that_waited_is_stored_with_both_times(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let arrived = now_ms();
    let from = arrived - 40 * MINUTE;

    let answer = send(&app, &day(&kit, &ana, from)).await;
    answer.assert_ok();
    let body = answer.json();
    assert_eq!(body["through"], 5);
    let results = body["results"].as_array().unwrap();
    assert_eq!(results.len(), 5);
    for (result, seq) in results.iter().zip(1..) {
        assert_eq!(result["result"], "stored", "{result}");
        assert_eq!(result["seq"], seq);
        assert_eq!(result["key"], json!(key(seq)));
    }
    assert_eq!(results[1]["body"]["total_minor"], 39_000);
    assert_eq!(results[4]["body"]["summary"]["expected_minor"], 89_000);

    let rows = records().await;
    for (row, i) in rows.iter().zip(0..) {
        assert_eq!(row.outcome, RecordOutcome::Stored);
        assert_eq!(row.made_ms, from + i * MINUTE);
        assert!(row.arrived_ms >= arrived && row.time_certain);
        assert_eq!(row.sign_in_id, Some(ana.sign_in));
    }
    let shift = Shift::query().first().await.unwrap().unwrap();
    assert_eq!(shift.opened_ms, from);
    assert!(shift.opened_arrived_ms >= arrived);
    assert_eq!(shift.closed_ms, Some(from + 4 * MINUTE));
    assert_eq!(shift.opened_by, ana.user);
    let sale = Sale::query().first().await.unwrap().unwrap();
    assert_eq!(sale.ts_ms, from + MINUTE);
    assert!(sale.arrived_ms >= arrived);
    assert_eq!(sale.shift_id, Some(shift.id));
    assert_eq!(sale.phone_id, Some(kit.phone.id));
    let void = VoidRequest::query().first().await.unwrap().unwrap();
    assert_eq!(void.sale_id, sale.id);
    assert_eq!(void.ts_ms, from + 2 * MINUTE);
    intact().await;
}

#[laravel::test]
async fn f013_records_waiting_ones_need_no_session_and_no_live_tablet(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let signed_out = app
        .delete("/api/attendant/v1/sessions/current")
        .header("x-wattlark-app", APP)
        .token(&ana.token)
        .await;
    signed_out.assert_status(204);
    let open = ana.record(1, "shift_open", now_ms() - 40 * MINUTE, opening());
    only(&send(&app, &[open]).await, "stored");

    app::actions::phones::revoke(kit.pos.owner.id, &kit.phone, now_ms())
        .await
        .unwrap();
    let data = sale(&kit, json!({ "key": key(1) }));
    let sold = ana.record(2, "sale", now_ms() - 30 * MINUTE, data);
    only(&send(&app, &[sold]).await, "stored");
}

#[laravel::test]
async fn f013_records_a_known_key_gives_its_first_answer_and_changes_nothing(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let day = day(&kit, &ana, now_ms() - 40 * MINUTE);
    let first = send(&app, &day).await.json();
    app.travel(5.minutes());
    let again = send(&app, &day).await.json();
    let told = |body: &Value| -> Vec<Value> {
        let results = body["results"].as_array().unwrap();
        let one = |r: &Value| json!([r["seq"], r["key"], r["result"], r["body"]["id"]]);
        results.iter().map(one).collect()
    };
    assert_eq!(told(&first), told(&again));
    assert_eq!(first["through"], again["through"]);
    assert_eq!(records().await.len(), 5);
    assert_eq!(Sale::query().count().await.unwrap(), 1);

    // An asked record whose answer was lost is found by its key, though its session has ended.
    let ana = sign_in(&app, "ana").await;
    let open = ana.record(6, "shift_open", 0, opening());
    let shift = only(&ask(&app, &ana.token, &open).await, "stored");
    let data = json!({ "shift": { "id": shift["id"] }, "counted_minor": 50_000 });
    let close = ana.record(7, "shift_close", 0, data);
    let closed = only(&ask(&app, &ana.token, &close).await, "stored");
    let mut changed = close.clone();
    changed["data"]["counted_minor"] = json!(1);
    let answer = ask(&app, &ana.token, &changed).await;
    assert_eq!(only(&answer, "stored"), closed);
    intact().await;
}

#[laravel::test]
async fn f013_records_one_that_cannot_be_stored_is_held(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 40 * MINUTE;
    let lost = sale(&kit, json!({ "key": key(99) }));
    let mut unknown_kind = ana.record(3, "sale", from + 2 * MINUTE, json!({}));
    unknown_kind["kind"] = json!("refund");
    let mut stranger = ana.record(4, "shift_open", from + 3 * MINUTE, opening());
    stranger["attendant"] = json!(kit.pos.ben.id);
    let sent = [
        ana.record(1, "sale", from, lost),
        ana.record(2, "sale", from + MINUTE, json!({ "lines": "none" })),
        unknown_kind,
        stranger,
        ana.record(5, "shift_open", from + 4 * MINUTE, opening()),
    ];
    let answer = send(&app, &sent).await;
    answer.assert_ok();
    let body = answer.json();
    assert_eq!(body["through"], 5);
    for (i, reason) in [
        "cannot_store",
        "unreadable",
        "unreadable",
        "unknown_sign_in",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(body["results"][i]["result"], "held", "{body}");
        assert_eq!(body["results"][i]["body"]["reason"], *reason, "{body}");
    }
    assert_eq!(body["results"][4]["result"], "stored");
    assert_eq!(send(&app, &sent).await.json(), body);

    let rows = records().await;
    assert_eq!(rows[0].held_reason, Some(HeldReason::CannotStore));
    let payload: Value = serde_json::from_str(&rows[0].payload).unwrap();
    assert_eq!(payload, sent[0]);
    assert_eq!(rows[2].kind, None);
    assert_eq!(Sale::query().count().await.unwrap(), 0);
    intact().await;
}

#[laravel::test]
async fn f013_records_a_time_out_of_order_is_moved_and_marked(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let now = now_ms();
    let from = now - 40 * MINUTE;
    let unsure = {
        let mut r = ana.record(3, "stock", from + MINUTE, stock_in(&kit, 1));
        r["time_certain"] = json!(false);
        r
    };
    let answer = send(
        &app,
        &[
            ana.record(1, "stock", from, stock_in(&kit, 1)),
            ana.record(2, "stock", from - 5 * MINUTE, stock_in(&kit, 1)),
            unsure,
            ana.record(4, "stock", now + 60 * MINUTE, stock_in(&kit, 1)),
        ],
    )
    .await;
    answer.assert_ok();
    let rows = records().await;
    assert_eq!((rows[0].made_ms, rows[0].time_certain), (from, true));
    assert_eq!((rows[1].made_ms, rows[1].time_certain), (from, false));
    assert_eq!(
        (rows[2].made_ms, rows[2].time_certain),
        (from + MINUTE, false)
    );
    assert_eq!(
        (rows[3].made_ms, rows[3].time_certain),
        (rows[3].arrived_ms, false)
    );
    let entry = StockEntry::query()
        .filter(StockEntry::submit_key.eq(Some(key(2))))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!((entry.ts_ms, entry.time_certain), (from, false));
    intact().await;
}

#[laravel::test]
async fn f013_records_a_failure_at_the_third_keeps_the_first_two(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 40 * MINUTE;
    let close = json!({ "shift": { "key": key(1) }, "counted_minor": 50_000 });
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "shift_close", from + MINUTE, close),
        ana.record(3, "stock", from + 2 * MINUTE, stock_in(&kit, 1)),
        ana.record(4, "shift_open", from + 3 * MINUTE, opening()),
    ];
    let rename = |a: &str, b: &str| format!("ALTER TABLE {a} RENAME TO {b}");
    f013_common::f010::f003::ledger::run(&rename("stock_entries", "gone"))
        .await
        .unwrap();
    let answer = send(&app, &sent).await;
    answer.assert_ok();
    let body = answer.json();
    assert_eq!(body["results"].as_array().unwrap().len(), 2, "{body}");
    assert_eq!(body["through"], 2);
    let first = send(&app, &sent[2..]).await;
    first.assert_status(500);
    first.assert_json_path("code", json!("internal"));
    assert_eq!(records().await.len(), 2);

    f013_common::f010::f003::ledger::run(&rename("gone", "stock_entries"))
        .await
        .unwrap();
    let body = send(&app, &sent).await.json();
    assert_eq!(body["through"], 4, "{body}");
    assert_eq!(records().await.len(), 4);
}

#[laravel::test]
async fn f013_records_a_wrong_request_stores_nothing(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let now = now_ms();
    let open = |seq| ana.record(seq, "shift_open", now, opening());
    let mut keyless = open(1);
    keyless.as_object_mut().unwrap().remove("key");
    let mut short = open(1);
    short["key"] = json!("short");
    let many: Vec<Value> = (1..=51).map(open).collect();
    for wrong in [
        vec![],
        many,
        vec![open(2), open(1)],
        vec![open(1), open(1)],
        vec![keyless],
        vec![short],
        vec![open(0)],
    ] {
        let answer = send(&app, &wrong).await;
        answer.assert_status(422);
        answer.assert_json_path("code", json!("invalid"));
    }
    let two = app
        .post("/api/attendant/v1/records")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", PHONE_TOKEN)
        .token(&ana.token)
        .json(json!({ "attended": true, "records": [open(1), open(2)] }))
        .await;
    two.assert_status(422);
    let unreadable = ana.record(1, "sale", now, json!({ "lines": [] }));
    let answer = ask(&app, &ana.token, &unreadable).await;
    answer.assert_status(422);
    answer.assert_json_path("code", json!("invalid"));

    let unknown = app
        .post("/api/attendant/v1/records")
        .header("x-wattlark-app", APP)
        .header("x-wattlark-phone", "another-phone-token")
        .json(json!({ "attended": false, "records": [open(1)] }))
        .await;
    unknown.assert_status(401);
    unknown.assert_json_path("code", json!("not_enrolled"));
    let old = app
        .post("/api/attendant/v1/records")
        .header("x-wattlark-phone", PHONE_TOKEN)
        .json(json!({ "attended": false, "records": [open(1)] }))
        .await;
    old.assert_status(426);
    nothing_stored(&kit).await;
}

#[laravel::test]
async fn f013_records_asking_needs_a_live_session_of_the_same_sign_in(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    let ben = sign_in(&app, "ben").await;
    let open = |who: &Signed| who.record(1, "shift_open", now_ms(), opening());

    let ended = ask(&app, &ana.token, &open(&ana)).await;
    ended.assert_status(401);
    ended.assert_json_path("code", json!("replaced"));
    let other = ask(&app, &ben.token, &open(&ana)).await;
    other.assert_status(401);
    other.assert_json_path("code", json!("no_session"));
    let unknown = ask(&app, "nothing", &open(&ben)).await;
    unknown.assert_status(401);
    unknown.assert_json_path("code", json!("no_session"));
    nothing_stored(&kit).await;

    // Sending is by the machine: it does not count as use by the attendant.
    let used = PhoneSession::by_token(&ben.token).await.unwrap().unwrap();
    app.travel(5.minutes());
    only(&ask(&app, &ben.token, &open(&ben)).await, "stored");
    let after = PhoneSession::by_token(&ben.token).await.unwrap().unwrap();
    assert_eq!(after.last_active_ms, used.last_active_ms);
}

#[laravel::test]
async fn f013_records_nothing_is_stored_while_the_history_is_broken(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.swap(AuditGate::new(false));
    let open = ana.record(1, "shift_open", now_ms(), opening());
    for answer in [
        send(&app, std::slice::from_ref(&open)).await,
        ask(&app, &ana.token, &open).await,
    ] {
        answer.assert_status(503);
        answer.assert_json_path("code", json!("audit_broken"));
    }
    nothing_stored(&kit).await;
}

#[laravel::test]
async fn f013_records_read_answers_tell_both_times_and_the_keys(app: Application) {
    let kit = kit().await;
    let ana = sign_in(&app, "ana").await;
    app.travel(60.minutes());
    let from = now_ms() - 40 * MINUTE;
    let shift = json!({ "key": key(1) });
    let mut unsure = ana.record(3, "sale", now_ms() - 30_000, sale(&kit, shift.clone()));
    unsure["time_certain"] = json!(false);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale(&kit, shift)),
        unsure,
    ];
    send(&app, &sent).await.assert_ok();

    let current = api_get(&app, "/shifts/current", &ana.token).await;
    current.assert_ok();
    let body = current.json();
    assert_eq!(body["key"], json!(key(1)));
    assert_eq!(body["opened_ms"], from);
    let (newer, older) = (&body["sales"][0], &body["sales"][1]);
    assert_eq!(older["key"], json!(key(2)));
    assert_eq!(older["ts_ms"], from + MINUTE);
    assert!(older["arrived_ms"].as_i64().unwrap() > from + 30 * MINUTE);
    assert_eq!(older["late"], true);
    assert_eq!(older["time_certain"], true);
    assert_eq!(newer["key"], json!(key(3)));
    assert_eq!(newer["late"], false);
    assert_eq!(newer["time_certain"], false);
}
