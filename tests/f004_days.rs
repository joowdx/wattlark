//! 004 User Story 3: the owner looks at a day or a range of days.

mod f003_common;
mod f004_common;

use f004_common::*;
use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY2: &str = "2026-12-02";

fn url(k: &Kit, query: &str) -> String {
    format!("/shops/{}/reconciliations?{query}", k.p.shop.id)
}

async fn days(app: &Application, k: &Kit, query: &str) -> AssertablePage {
    let page = k.page(app, &url(k, query)).await;
    page.component("Reconciliation/Index");
    page
}

fn total(p: &AssertablePage, key: &str) -> i64 {
    p.prop("totals").unwrap()[key].as_i64().unwrap()
}

fn no_shift(p: &AssertablePage) -> Vec<Value> {
    p.prop("no_shift")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn names(p: &AssertablePage) -> Vec<String> {
    let mut names: Vec<String> = rows(p)
        .iter()
        .map(|r| r["machine"]["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    names
}

#[laravel::test]
async fn f004_as3_1_two_days_sum_to_the_per_day_views(app: Application) {
    let k = kit(&app).await;
    k.set_clock(&format!("{DAY2}T20:00"));
    let one = k.shift(&k.p.ana, "08:00").await;
    k.sell(&one, &k.washer1, 2, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:20").await;
    k.cycle(&k.washer1, "09:30", "10:30").await;
    k.sell(&one, &k.dryer1, 1, "08:15").await;
    k.close(&one, "14:00").await;
    let two = k.shift(&k.p.ben, &format!("{DAY2}T08:00")).await;
    k.sell(&two, &k.washer1, 1, &format!("{DAY2}T08:10")).await;
    k.cycle(
        &k.washer1,
        &format!("{DAY2}T08:20"),
        &format!("{DAY2}T09:20"),
    )
    .await;
    k.sell(&two, &k.washer2, 1, &format!("{DAY2}T08:30")).await;
    k.close(&two, &format!("{DAY2}T14:00")).await;

    let first = days(&app, &k, &format!("from={DAY}&to={DAY}")).await;
    let second = days(&app, &k, &format!("from={DAY2}&to={DAY2}")).await;
    let both = days(&app, &k, &format!("from={DAY}&to={DAY2}")).await;
    assert_eq!(
        both.prop("period").cloned(),
        Some(json!({"kind": "days", "from": DAY, "to": DAY2, "attendant": null}))
    );
    let w1 = row(&both, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["counted"].clone()),
        (json!(3), json!(3))
    );
    assert_eq!(w1["verdict"], "matches");
    let w2 = row(&both, "Washer 2");
    assert_eq!(
        (w2["verdict"].clone(), w2["by"].clone()),
        (json!("more_sold"), json!(1))
    );
    for key in ["sold", "counted"] {
        assert_eq!(
            total(&both, key),
            total(&first, key) + total(&second, key),
            "{key}"
        );
    }
    assert_eq!(total(&both, "sold"), 5);
}

#[laravel::test]
async fn f004_as3_2_the_attendant_filter_keeps_only_her_shifts(app: Application) {
    let k = kit(&app).await;
    let ana = k.shift(&k.p.ana, "08:00").await;
    k.sell(&ana, &k.washer1, 1, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:20").await;
    k.close(&ana, "12:00").await;
    let ben = k.shift(&k.p.ben, "12:00").await;
    k.sell(&ben, &k.washer1, 2, "12:10").await;
    k.cycle(&k.washer1, "13:00", "14:00").await;
    k.close(&ben, "16:00").await;
    k.cycle(&k.washer1, "17:00", "18:00").await;

    let p = days(
        &app,
        &k,
        &format!("from={DAY}&to={DAY}&attendant={}", k.p.ana.id),
    )
    .await;
    let w1 = row(&p, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["counted"].clone()),
        (json!(1), json!(1))
    );
    assert!(no_shift(&p).is_empty(), "no shift is no attendant's");
    assert_eq!(p.prop("period").unwrap()["attendant"], json!(k.p.ana.id));
    let attendants: Vec<Value> = p.prop("attendants").unwrap().as_array().unwrap().clone();
    assert!(attendants.iter().any(|a| a["username"] == k.p.ana.username));
    assert!(attendants.iter().any(|a| a["username"] == k.p.ben.username));

    let everyone = days(&app, &k, &format!("from={DAY}&to={DAY}")).await;
    assert_eq!(row(&everyone, "Washer 1")["sold"], 3);
}

#[laravel::test]
async fn f004_as3_3_cycles_with_no_shift_open_are_listed_apart(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 2, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:20").await;
    k.close(&s, "12:00").await;
    k.cycle(&k.washer1, "12:05", "13:00").await;
    k.cycle(&k.washer1, "15:00", "16:00").await;
    k.cycle(&k.dryer1, "06:00", "07:00").await;

    let p = days(&app, &k, &format!("from={DAY}&to={DAY}")).await;
    let w1 = row(&p, "Washer 1");
    assert_eq!(
        (w1["counted"].clone(), w1["in_grace"].clone()),
        (json!(2), json!(1))
    );
    assert_eq!(w1["verdict"], "matches");
    let apart = no_shift(&p);
    assert_eq!(apart.len(), 2, "{apart:?}");
    let by_name = |name: &str| {
        apart
            .iter()
            .find(|n| n["machine"]["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("{name} not listed"))
    };
    for name in ["Washer 1", "Dryer 1"] {
        let n = by_name(name);
        assert_eq!((&n["sold"], &n["counted"]), (&json!(0), &json!(1)));
        assert_eq!(n["verdict"], "more_counted", "{name}");
    }
}

#[laravel::test]
async fn f004_as3_4_bad_dates_are_refused_and_kept(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.close(&s, "12:00").await;

    let refused = app
        .get(url(&k, "from=2026-13-01&to=2026-12-01"))
        .acting_as(&k.p.owner)
        .await;
    refused.assert_status(400);
    refused
        .assert_inertia()
        .has("fields.from")
        .has_count("rows", 0)
        .equals("filters.from", "2026-13-01");
    app.get(url(&k, "from=2026-12-02&to=2026-12-01"))
        .acting_as(&k.p.owner)
        .await
        .assert_inertia()
        .has("fields.to");
    let stranger = app
        .get(url(&k, &format!("attendant={}", k.p.stranger.id)))
        .acting_as(&k.p.owner)
        .await;
    stranger.assert_status(400);
    stranger.assert_inertia().has("fields.attendant");
}

#[laravel::test]
async fn f004_as3_5_days_run_midnight_to_midnight_shop_time(app: Application) {
    let k = kit(&app).await;
    k.set_clock(&format!("{DAY2}T20:00"));
    // 07:00 in Manila is still 1 December in UTC.
    let s = k.shift(&k.p.ana, &format!("{DAY2}T07:00")).await;
    k.sell(&s, &k.washer1, 1, &format!("{DAY2}T07:10")).await;
    k.close(&s, &format!("{DAY2}T09:00")).await;

    let first = days(&app, &k, &format!("from={DAY}&to={DAY}")).await;
    assert!(rows(&first).is_empty());
    let second = days(&app, &k, &format!("from={DAY2}&to={DAY2}")).await;
    assert_eq!(row(&second, "Washer 1")["sold"], 1);
}

#[laravel::test]
async fn no_query_opens_today(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;

    let p = days(&app, &k, "").await;
    assert_eq!(p.prop("period").unwrap()["from"], DAY);
    assert_eq!(p.prop("period").unwrap()["to"], DAY);
    assert_eq!(p.prop("open"), Some(&json!(true)));
    assert_eq!(row(&p, "Washer 1")["sold"], 1);
}

#[laravel::test]
async fn a_shift_crossing_midnight_counts_once_on_the_day_it_opened(app: Application) {
    let k = kit(&app).await;
    k.set_clock(&format!("{DAY2}T20:00"));
    let s = k.shift(&k.p.ana, "22:00").await;
    k.sell(&s, &k.washer1, 2, "22:10").await;
    k.cycle(&k.washer1, "22:20", "23:20").await;
    k.cycle(
        &k.washer1,
        &format!("{DAY2}T00:30"),
        &format!("{DAY2}T01:30"),
    )
    .await;
    k.close(&s, &format!("{DAY2}T02:00")).await;

    let first = days(&app, &k, &format!("from={DAY}&to={DAY}")).await;
    let w1 = row(&first, "Washer 1");
    assert_eq!(
        (w1["sold"].clone(), w1["counted"].clone()),
        (json!(2), json!(2))
    );
    let second = days(&app, &k, &format!("from={DAY2}&to={DAY2}")).await;
    assert!(rows(&second).is_empty());
    assert!(no_shift(&second).is_empty());
}

#[laravel::test]
async fn a_machine_retired_before_the_range_with_no_activity_is_not_listed(app: Application) {
    let k = kit(&app).await;
    let id = k.washer2.id;
    db::query!("UPDATE machines SET active = FALSE WHERE id = {id}")
        .update()
        .await
        .unwrap();
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.close(&s, "12:00").await;

    let p = days(&app, &k, &format!("from={DAY}&to={DAY}")).await;
    assert_eq!(names(&p), ["Dryer 1", "Washer 1"]);
}
