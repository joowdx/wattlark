//! 027 US7: what a sale made without a connection used.

mod f027_common;

use f027_common::f018::f014::f010::f003::ledger::run;
use f027_common::*;
use laravel::testing::prelude::*;

/// Moves every use that was set by now back to the start of the hour, before Ana's sales.
async fn since_the_start(s: &Store) {
    let moved = format!("UPDATE use_sets SET from_ms = {}", s.from - MINUTE);
    // The table refuses updates: the trigger is away only here.
    let trigger = one("SELECT sql FROM sqlite_schema WHERE type = 'trigger'
         AND tbl_name = 'use_sets' AND sql LIKE '%BEFORE UPDATE%'")
    .await;
    let name = one("SELECT name FROM sqlite_schema WHERE type = 'trigger'
         AND tbl_name = 'use_sets' AND sql LIKE '%BEFORE UPDATE%'")
    .await;
    for sql in [format!("DROP TRIGGER {name}"), moved, trigger] {
        run(&sql).await.unwrap();
    }
}

#[laravel::test]
async fn f027_as7_2_the_use_at_the_time_of_the_sale_counts(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    since_the_start(&s).await;
    // The owner changes it now, after the sale was made and before it arrives.
    s.saved(
        &app,
        s.wash(),
        json!({ "uses": [uses(&s.ariel, 5), uses(&s.surf, 1)] }),
    )
    .await;
    let sale = s.waited(2, 10, &[s.a_wash(3)]);
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    assert_eq!(moved(&s.ariel).await, [used(3, "Wash")]);
    assert_eq!(moved(&s.surf).await, []);
    assert_eq!(on_hand(&s.ariel).await, 21);
}

#[laravel::test]
async fn f027_as7_3_a_waited_sale_that_uses_more_than_there_is_is_stored(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    since_the_start(&s).await;
    let sale = s.waited(2, 10, &[s.a_wash(30)]);
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    assert_eq!(on_hand(&s.ariel).await, -6);
    let answer = api_get(&app, "/stock", &s.ana.token).await.json();
    let rows = answer["items"].as_array().unwrap();
    let ariel = rows.iter().find(|r| r["id"] == json!(s.ariel.id)).unwrap();
    assert_eq!(
        (&ariel["on_hand"], &ariel["below_zero"]),
        (&json!(-6), &json!(true))
    );
}

/// An older app does not know Not sold, whose products have no price (T039).
#[laravel::test]
async fn f027_an_app_from_before_not_sold_must_update(app: Application) {
    let s = store(&app).await;
    let asked = |version: &str| {
        app.get("/api/attendant/v1/catalogue")
            .header("x-wattlark-app", version)
            .token(&s.ana.token)
    };
    let old = asked("10").await;
    old.assert_status(426);
    old.assert_json_path("code", json!("app_outdated"));
    asked("11").await.assert_ok();
}
