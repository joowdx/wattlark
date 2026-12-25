//! 004 User Story 4: one machine's sales, cycles and blind stretches on one timeline.

mod f003_common;
mod f004_common;

use std::time::Instant;

use app::models::{ApplianceProfile, GapCause, Machine, MachineKind, Meter, Shift};
use f004_common::witness::Mark;
use f004_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn url(m: &Machine, query: &str) -> String {
    format!("/machines/{}/reconciliation?{query}", m.id)
}

async fn timeline(app: &Application, k: &Kit, m: &Machine, s: &Shift) -> AssertablePage {
    let page = k.page(app, &url(m, &format!("shift={}", s.id))).await;
    page.component("Reconciliation/Machine");
    page
}

fn entries(p: &AssertablePage) -> Vec<Value> {
    p.prop("entries")
        .and_then(Value::as_array)
        .cloned()
        .expect("entries")
}

fn at(e: &Value) -> i64 {
    match e["kind"].as_str().unwrap() {
        "put_in" => e["ts_ms"].as_i64(),
        "stretch" => e["stretch"]["from_ms"].as_i64(),
        _ => e["started_ms"].as_i64(),
    }
    .unwrap()
}

#[laravel::test]
async fn f004_as4_1_six_entries_in_time_order(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer2, 1, "08:10").await;
    k.cycle(&k.washer2, "08:20", "09:00").await;
    k.cycle(&k.washer2, "09:30", "10:10").await;
    k.gap(
        &k.meters[1],
        "10:30",
        Some("10:50"),
        GapCause::MeterUnreachable,
    )
    .await;
    k.sell(&s, &k.washer2, 1, "11:00").await;
    k.cycle(&k.washer2, "12:00", "12:40").await;
    k.cycle(&k.washer1, "12:00", "12:40").await;
    let s = k.close(&s, "14:00").await;

    let index = k.page(&app, &Kit::shift_url(&s)).await;
    let href = row(&index, "Washer 2")["href"].as_str().unwrap().to_owned();
    assert_eq!(href, url(&k.washer2, &format!("shift={}", s.id)));

    let p = timeline(&app, &k, &k.washer2, &s).await;
    assert_eq!(p.prop("machine").unwrap()["name"], "Washer 2");
    let r = p.prop("row").cloned().unwrap();
    assert_eq!(
        (r["sold"].clone(), r["counted"].clone()),
        (json!(2), json!(3))
    );
    let list = entries(&p);
    let kinds: Vec<&str> = list.iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["put_in", "cycle", "cycle", "stretch", "put_in", "cycle"]
    );
    let times: Vec<i64> = list.iter().map(at).collect();
    let want: Vec<i64> = ["08:10", "08:20", "09:30", "10:30", "11:00", "12:00"]
        .iter()
        .map(|t| k.at(t))
        .collect();
    assert_eq!(times, want);
    assert_eq!(list[3]["stretch"]["cause"], "meter_unreachable");
    assert_eq!(list[1]["ended_ms"], k.at("09:00"));
}

#[laravel::test]
async fn f004_as4_2_wash_times_two_is_an_entry_for_each_put_in(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 2, "08:10").await;
    let s = k.close(&s, "14:00").await;

    let list = entries(&timeline(&app, &k, &k.washer1, &s).await);
    assert_eq!(list.len(), 2, "{list:?}");
    assert_eq!(list[0], list[1]);
    assert_eq!(
        list[0],
        json!({
            "kind": "put_in",
            "ts_ms": k.at("08:10"),
            "attendant": k.p.ana.username,
            "number": 1,
            "item": k.p.wash.name,
            "owed": false,
            "state": "recorded",
            "state_label": "Recorded",
        })
    );
}

#[laravel::test]
async fn f004_as4_3_nothing_is_paired_and_no_mode_is_named(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    let sale = k.sell(&s, &k.washer1, 1, "08:10").await;
    k.void(&sale, None, "08:15").await;
    k.cycle_marked(&k.washer1, "08:20", "09:00", &[Mark::Boundary])
        .await;
    k.cycle_marked(&k.washer1, "09:01", "09:40", &[Mark::Boundary])
        .await;
    k.unrecognised(&k.washer1, "10:00", "10:05").await;
    k.gap(&k.meters[0], "11:00", Some("11:10"), GapCause::MeterError)
        .await;
    let s = k.close(&s, "14:00").await;

    let list = entries(&timeline(&app, &k, &k.washer1, &s).await);
    assert_eq!(list.len(), 5);
    for e in &list {
        let allowed: &[&str] = match e["kind"].as_str().unwrap() {
            "put_in" => &[
                "kind",
                "ts_ms",
                "attendant",
                "item",
                "number",
                "owed",
                "state",
                "state_label",
            ],
            "cycle" => &[
                "kind",
                "started_ms",
                "ended_ms",
                "status",
                "flags",
                "flags_label",
                "in_grace",
            ],
            "stretch" => &["kind", "stretch"],
            "unrecognised" => &["kind", "started_ms", "ended_ms"],
            other => panic!("unexpected kind {other}"),
        };
        let keys: Vec<&String> = e.as_object().unwrap().keys().collect();
        assert!(
            keys.iter().all(|key| allowed.contains(&key.as_str())),
            "{e}"
        );
    }
    let text = serde_json::to_string(&list).unwrap().to_lowercase();
    for word in [
        "mode",
        "programme",
        "program",
        "paired",
        "cycle_id",
        "sale_id",
    ] {
        assert!(!text.contains(word), "{word} in {text}");
    }
    let sale = list.iter().find(|e| e["kind"] == "put_in").unwrap();
    assert_eq!(sale["state"], "void_pending");
    let cycle = list.iter().find(|e| e["kind"] == "cycle").unwrap();
    assert_eq!(cycle["flags"], json!(["boundary_uncertain"]));
}

#[laravel::test]
async fn f004_as4_4_a_running_cycle_is_shown_and_counted(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.cycle_marked(&k.washer1, "19:30", "19:30", &[Mark::Running])
        .await;

    let p = timeline(&app, &k, &k.washer1, &s).await;
    let cycle = entries(&p)
        .into_iter()
        .find(|e| e["kind"] == "cycle")
        .unwrap();
    assert_eq!(
        (cycle["status"].clone(), cycle["ended_ms"].clone()),
        (json!("in_progress"), Value::Null)
    );
    assert_eq!(p.prop("row").unwrap()["counted"], 1);
    assert_eq!(p.prop("row").unwrap()["verdict"], "matches");
    assert_eq!(p.prop("open"), Some(&json!(true)));
}

#[laravel::test]
async fn the_page_opened_from_a_days_view_keeps_those_days(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.close(&s, "12:00").await;

    let days = format!("from={DAY}&to={DAY}");
    let index = k
        .page(
            &app,
            &format!("/shops/{}/reconciliations?{days}", k.p.shop.id),
        )
        .await;
    let href = row(&index, "Washer 1")["href"].as_str().unwrap().to_owned();
    assert_eq!(href, url(&k.washer1, &days));
    let p = k.page(&app, &href).await;
    p.component("Reconciliation/Machine");
    assert_eq!(
        p.prop("period").cloned(),
        Some(json!({"kind": "days", "from": DAY, "to": DAY, "attendant": null}))
    );
    assert_eq!(entries(&p).len(), 1);
}

#[laravel::test]
async fn a_shift_together_with_days_is_refused_on_shift(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    let refused = app
        .get(url(&k.washer1, &format!("shift={}&from={DAY}", s.id)))
        .acting_as(&k.p.owner)
        .await;
    refused.assert_status(400);
    refused
        .assert_inertia()
        .has("fields.shift")
        .has_count("entries", 0);
}

#[laravel::test]
async fn another_shops_machine_or_shift_is_not_found(app: Application) {
    let k = kit(&app).await;
    app.get(format!(
        "/machines/{}/reconciliation",
        laravel::str::uuid7()
    ))
    .acting_as(&k.p.owner)
    .await
    .assert_status(404);
    let their_shift = open_shift(k.p.other_shop.id, &k.p.stranger, k.at("08:00")).await;
    app.get(url(&k.washer1, &format!("shift={}", their_shift.id)))
        .acting_as(&k.p.owner)
        .await
        .assert_status(404);
    app.get(url(&k.washer1, ""))
        .acting_as(&k.p.ana)
        .await
        .assert_status(403);
}

#[laravel::test]
async fn f004_sc005_ten_machines_two_hundred_sales_under_two_seconds(app: Application) {
    let k = kit(&app).await;
    let mut machines = vec![k.washer1.clone(), k.washer2.clone(), k.dryer1.clone()];
    let since = k.at("00:00");
    for i in 3..10 {
        let m = Machine::factory()
            .recycle(&k.p.shop)
            .state(move |m, _| {
                m.name(format!("Washer {i}"))
                    .kind(MachineKind::Washer)
                    .profile_id(ApplianceProfile::shipped_id("lg-front-loader", 2))
            })
            .create()
            .await
            .unwrap();
        let meter = Meter::factory()
            .with_channels(1)
            .recycle(&k.p.shop)
            .create()
            .await
            .unwrap();
        assign(&m, &meter, since).await;
        machines.push(m);
    }
    let s = k.shift(&k.p.ana, "06:00").await;
    for i in 0..200 {
        let m = &machines[i % machines.len()];
        let minute = 6 * 60 + 5 + i as i64 * 3;
        let start = format!("{:02}:{:02}", minute / 60, minute % 60);
        k.sell(&s, m, 1, &start).await;
        k.cycle(m, &start, &start).await;
    }
    let s = k.close(&s, "19:00").await;

    let started = Instant::now();
    let index = k.page(&app, &Kit::shift_url(&s)).await;
    assert!(
        started.elapsed().as_secs_f64() < 2.0,
        "{:?}",
        started.elapsed()
    );
    assert_eq!(rows(&index).len(), 10);
    let started = Instant::now();
    let p = timeline(&app, &k, &machines[4], &s).await;
    assert!(
        started.elapsed().as_secs_f64() < 2.0,
        "{:?}",
        started.elapsed()
    );
    assert_eq!(entries(&p).len(), 40);
}
