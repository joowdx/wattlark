//! 003 AS4-3 and AS4-5: one shift with every sale and void, and what each item sold over a range
//! of the shop's days.

mod f003_common;

use f003_common::shifts::*;
use f003_common::voids::*;
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn f003_as4_3_a_shift_shows_every_sale_and_void(app: Application) {
    let d = two_days(&app).await;
    let p = &d.p;
    app.get(format!("/shifts/{}", d.bens.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("Shifts/Show")
        .equals("shift.id", json!(d.bens.id))
        .has_count("sales", 2)
        .equals("sales.0.lines.0.item_name", "Wash")
        .equals("sales.0.lines.0.machine.name", "Washer 1")
        .equals("sales.0.lines.0.unit_price.minor", 6_000)
        .equals("sales.0.state", "recorded")
        .equals("sales.1.id", json!(d.voided.id))
        .equals("sales.1.state", "voided")
        .equals("sales.1.voids.0.reason", "rang up twice")
        .equals("sales.1.voids.0.decision.by", "owner")
        .has_count("pending_at_close", 0);
    app.get(format!("/shifts/{}", d.anas.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("sales.1.payment", "gcash")
        .equals("sales.1.gcash_ref", "GC20261201")
        .equals("can_close", false);

    // A request still waiting when the shift closed is listed with the close.
    let wash = [p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ben, p, &d.bens, None, &wash).await;
    request_void(&app, &p.ben, p, &sale, "customer left").await;
    app.post(format!("/shifts/{}/closing", d.bens.id))
        .acting_as(&p.ben)
        .from(&p.counter())
        .form([("counted", "620.00")])
        .await;
    app.get(format!("/shifts/{}", d.bens.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .has_count("pending_at_close", 1)
        .equals("pending_at_close.0.reason", "customer left");

    // Not to an attendant, even their own.
    app.get(format!("/shifts/{}", d.anas.id))
        .acting_as(&p.ana)
        .await
        .assert_status(403);
}

#[laravel::test]
async fn f003_as4_5_item_totals_exclude_voided_sales(app: Application) {
    let d = two_days(&app).await;
    let p = &d.p;
    let totals = |query: &str| {
        app.get(format!("{}?{query}", p.path("/item-sales")))
            .acting_as(&p.owner)
    };
    totals("from=2026-12-01&to=2026-12-02")
        .await
        .assert_inertia()
        .component("ItemSales")
        .has_count("rows", 2)
        .equals("rows.0.name", "Detergent")
        .equals("rows.0.quantity", 1)
        .equals("rows.0.amount.minor", 1_500)
        .equals("rows.1.name", "Wash")
        .equals("rows.1.kind", "washer")
        .equals("rows.1.quantity", 3)
        .equals("rows.1.amount.minor", 18_000)
        .equals("total.minor", 19_500)
        .equals(
            "filters",
            json!({ "from": "2026-12-01", "to": "2026-12-02" }),
        );
    totals("from=2026-12-02&to=2026-12-02")
        .await
        .assert_inertia()
        .has_count("rows", 1)
        .equals("rows.0.quantity", 1)
        .equals("total.minor", 6_000);
    totals("from=2026-12-03")
        .await
        .assert_inertia()
        .has_count("rows", 0)
        .equals("total.minor", 0);
    totals("to=yesterday")
        .await
        .assert_inertia()
        .has("fields.to");
}
