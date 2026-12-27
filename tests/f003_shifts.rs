//! 003 AS4-1, AS4-2 and AS4-4: the owner's shift list with its totals and filters, and closing a
//! shift its attendant left open.

use crate::f003_common;

use app::models::{Shift, User};
use f003_common::shifts::*;
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const HOUR: i64 = 3_600_000;

#[laravel::test]
async fn f003_as4_1_shifts_are_listed_newest_first_with_totals(app: Application) {
    let d = two_days(&app).await;
    let p = &d.p;
    app.get(p.path("/shifts"))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("Shifts/Index")
        .has_count("shifts", 2)
        .first("shifts", |s| {
            s.equals("id", json!(d.bens.id))
                .equals("attendant", "ben")
                .equals("closed_ms", json!(null))
                .equals("age_ms", 3 * HOUR)
                .equals("cash.minor", 6_000)
                .equals("voided.minor", 5_000)
                .equals("expected.minor", 56_000)
                .equals("counted", json!(null))
                .equals("clock_flag", true)
                .etc()
        })
        .equals("shifts.1.attendant", "ana")
        .equals("shifts.1.opened_ms", at(p, "2026-12-01T09:00"))
        .equals("shifts.1.closed_ms", at(p, "2026-12-01T17:00"))
        .equals("shifts.1.closed_by", "ana")
        .equals("shifts.1.age_ms", json!(null))
        .satisfies("shifts.1.methods", |m: Value| {
            taken_by(&m, "GCash") == 1_500
        })
        .equals("shifts.1.difference.minor", 0)
        .equals("shifts.1.clock_flag", false)
        .equals("totals.float.minor", 100_000)
        .equals("totals.cash.minor", 18_000)
        .satisfies("totals.methods", |m: Value| taken_by(&m, "GCash") == 1_500)
        .equals("totals.voided.minor", 5_000)
        .equals("totals.expected.minor", 118_000)
        .equals("totals.counted.minor", 62_000)
        .equals("totals.difference.minor", 0)
        .has_count("attendants", 2)
        .equals(
            "filters",
            json!({ "attendant": null, "from": null, "to": null }),
        );

    // An attendant has no shift list.
    app.get(p.path("/shifts"))
        .acting_as(&p.ana)
        .await
        .assert_status(403);
}

#[laravel::test]
async fn f003_as4_2_filters_narrow_the_list_and_the_totals(app: Application) {
    let d = two_days(&app).await;
    let p = &d.p;
    let list = |query: String| {
        app.get(format!("{}?{query}", p.path("/shifts")))
            .acting_as(&p.owner)
    };

    list(format!("attendant={}", p.ana.id))
        .await
        .assert_inertia()
        .has_count("shifts", 1)
        .equals("shifts.0.id", json!(d.anas.id))
        .equals("totals.cash.minor", 12_000)
        .equals("filters.attendant", json!(p.ana.id));
    // Shop-local days: 2 December is ben's shift only.
    list("from=2026-12-02&to=2026-12-02".into())
        .await
        .assert_inertia()
        .has_count("shifts", 1)
        .equals("shifts.0.id", json!(d.bens.id))
        .equals("totals.expected.minor", 56_000)
        .equals("totals.counted", json!(null))
        .equals("filters.from", "2026-12-02");
    list(format!("attendant={}&to=2026-12-01", p.ben.id))
        .await
        .assert_inertia()
        .has_count("shifts", 0)
        .equals("totals.cash.minor", 0);

    // A bad date is refused beside its field, the typed value kept.
    let refused = list("from=2026-13-01&to=2026-12-01".into()).await;
    refused.assert_status(400);
    refused
        .assert_inertia()
        .has("fields.from")
        .has_count("shifts", 0)
        .equals("filters.from", "2026-13-01");
    list("from=2026-12-02&to=2026-12-01".into())
        .await
        .assert_inertia()
        .has("fields.to");
}

#[laravel::test]
async fn f003_as4_4_the_owner_closes_an_abandoned_shift(app: Application) {
    let d = two_days(&app).await;
    let p = &d.p;
    // Ben went home and was then disabled.
    app.patch(format!("/users/{}", p.ben.id))
        .acting_as(&p.owner)
        .from(&p.path("/attendants"))
        .form([("enabled", "0")])
        .await;
    app.get(format!("/shifts/{}", d.bens.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("can_close", true);

    app.post(format!("/shifts/{}/closing", d.bens.id))
        .acting_as(&p.owner)
        .from(&format!("/shifts/{}", d.bens.id))
        .form([("counted", "560.00")])
        .await
        .assert_redirect_to(format!("/shifts/{}", d.bens.id));
    let closed = Shift::find(d.bens.id).await.unwrap().unwrap();
    assert_eq!(
        (
            closed.closed_by,
            closed.counted_minor,
            closed.expected_minor
        ),
        (Some(p.owner.id), Some(56_000), Some(56_000))
    );
    app.get(format!("/shifts/{}", d.bens.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("can_close", false)
        .equals("shift.closed_by", "owner")
        .equals("shift.attendant", "ben");

    // The next attendant can open the shop's shift.
    let anas = open_shift(&app, &p.ana, p).await;
    assert_ne!(anas.id, d.bens.id);
    assert!(!User::find(p.ben.id).await.unwrap().unwrap().enabled);
}
