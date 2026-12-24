//! 003 AS1-2 to AS1-4: recording a sale at the browser counter, the owner's since 010 FR-023.
//! Lines keep the price shown and machine services name one active machine of their kind.

mod f003_common;

use app::models::{AuditEntry, Machine, Outcome, Sale};
use f003_common::*;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn f003_as1_2_a_cash_sale_with_two_lines(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await, p.line(&p.detergent, 2).await];
    let key = submit_key(&app, &p.owner, &p).await;
    let before = app::support::now_ms();
    let r = record(&app, &p.owner, &p, &shift, sale_form(&key, None, &lines)).await;
    r.assert_redirect_to(p.counter());

    let sale = Sale::query().first().await.unwrap().unwrap();
    assert_eq!(
        (
            sale.shift_id,
            sale.recorded_by,
            sale.total_minor,
            sale.payment_ref.clone()
        ),
        (Some(shift.id), p.owner.id, 9_000, None)
    );
    assert!(sale.ts_ms >= before);
    let stored: Vec<_> = sale
        .lines()
        .await
        .unwrap()
        .into_iter()
        .map(|l| {
            (
                l.line_no,
                l.item_name,
                l.machine_id,
                l.quantity,
                l.unit_price_minor,
                l.line_total_minor,
            )
        })
        .collect();
    assert_eq!(
        stored,
        [
            (1, "Wash".to_owned(), Some(p.washer.id), 1, 6_000, 6_000),
            (2, "Detergent".to_owned(), None, 2, 1_500, 3_000),
        ]
    );

    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(sale.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("sale", "record")
    );
    let data = entry.data_json();
    assert_eq!(
        (&data["total_minor"], &data["payment"]),
        (&json!(9_000), &json!("cash"))
    );
    assert_eq!(data["lines"][1]["quantity"], json!(2));

    let page = app
        .get(p.counter())
        .acting_as(&p.owner)
        .with_cookies_from(&r)
        .await
        .assert_inertia();
    page.flash("success", "Recorded ₱90.00 in ana's shift.")
        .first("sales", |s| {
            s.equals("total", json!({ "minor": 9_000, "text": "₱90.00" }))
                .equals("payment", "cash")
                .equals("recorded_by", "owner")
                .equals("state", "recorded")
                .equals(
                    "lines.0.machine",
                    json!({ "id": p.washer.id, "name": "Washer 1" }),
                )
                .equals("lines.1.line_total.minor", 3_000)
                .etc()
        })
        .has("submit_key");
    assert_ne!(
        page.prop("submit_key").unwrap(),
        &json!(key),
        "a fresh key per sale"
    );
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("shift.cash.minor", 9_000)
        .equals("shift.expected.minor", 59_000);
}

#[laravel::test]
async fn f003_as1_2_a_changed_price_records_nothing(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.detergent, 1).await, p.line(&p.wash, 1).await];
    app.patch(format!("/items/{}", p.wash.id))
        .acting_as(&p.owner)
        .form([("price", "70.00")])
        .await;
    let key = submit_key(&app, &p.owner, &p).await;
    let page = record_page(&app, &p.owner, &p, &shift, sale_form(&key, None, &lines)).await;
    page.equals("errors._code", "price_changed")
        .first("items", |i| i.equals("name", "Wash").etc());
    assert_eq!(
        line_error(&page, "lines.1.item_id").as_deref(),
        Some("Price changed from ₱60.00 to ₱70.00.")
    );
    assert_eq!(count("sales").await, 0);

    // A retired item is refused on its line.
    app.patch(format!("/items/{}", p.detergent.id))
        .acting_as(&p.owner)
        .form([("active", "0")])
        .await;
    let page = record_page(
        &app,
        &p.owner,
        &p,
        &shift,
        sale_form(&key, None, &lines[..1]),
    )
    .await;
    assert_eq!(
        line_error(&page, "lines.0.item_id").as_deref(),
        Some("Detergent is no longer sold.")
    );
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f003_as1_2_an_empty_catalogue_is_explained(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    for item in [&p.wash, &p.dry, &p.detergent] {
        app.patch(format!("/items/{}", item.id))
            .acting_as(&p.owner)
            .form([("active", "0")])
            .await;
    }
    let key = submit_key(&app, &p.owner, &p).await;
    record_page(&app, &p.owner, &p, &shift, sale_form(&key, None, &[]))
        .await
        .has_count("items", 0)
        .has("errors.lines");
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f003_as1_3_gcash_needs_a_reference_and_is_not_cash(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.dry, 6).await];
    let key = submit_key(&app, &p.owner, &p).await;
    let no_ref = paid_form(&key, Some(p.gcash.id), None, &lines);
    record_page(&app, &p.owner, &p, &shift, no_ref)
        .await
        .has("errors.reference");
    for bad in ["12345", "GC-2026-12", &"9".repeat(33)] {
        record_page(
            &app,
            &p.owner,
            &p,
            &shift,
            sale_form(&key, Some(bad), &lines),
        )
        .await
        .has("errors.reference");
    }
    assert_eq!(count("sales").await, 0);

    let sale = sell(&app, &p.owner, &p, &shift, Some(" GC20261206 "), &lines).await;
    assert_eq!(sale.payment_ref.as_deref(), Some("GC20261206"));
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .satisfies("shift.methods", |m: Value| taken_by(&m, "GCash") == 30_000)
        .equals("shift.cash.minor", 0)
        .equals("shift.expected.minor", 50_000)
        .equals("sales.0.reference", "GC20261206");
}

#[laravel::test]
async fn f003_as1_3_a_used_gcash_reference_is_refused(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let first = sell(&app, &p.owner, &p, &shift, Some("REF123456"), &lines).await;
    let key = submit_key(&app, &p.owner, &p).await;
    let again = || sale_form(&key, Some("REF123456"), &lines);
    record_page(&app, &p.owner, &p, &shift, again())
        .await
        .equals("errors._code", "reference_used")
        .satisfies("errors.reference", |m: String| m.contains("₱60.00"));

    // A rejected void still holds the reference; a pending one frees it.
    void(&p, &first, Some(Outcome::Reject)).await;
    record_page(&app, &p.owner, &p, &shift, again())
        .await
        .equals("errors._code", "reference_used");
    void(&p, &first, None).await;
    let second = sell(&app, &p.owner, &p, &shift, Some("REF123456"), &lines).await;

    // So does an approved one.
    void(&p, &second, Some(Outcome::Approve)).await;
    sell(&app, &p.owner, &p, &shift, Some("REF123456"), &lines).await;
    assert_eq!(count("sales").await, 3);
}

#[laravel::test]
async fn f003_as1_4_a_machine_service_needs_an_active_machine_of_its_kind(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let retired = Machine::factory()
        .recycle(&p.shop)
        .state(|m, _| m.name("Washer 9"))
        .create()
        .await
        .unwrap();
    update!(Machine::query().filter(Machine::id.eq(retired.id)) { active: false })
        .await
        .unwrap();
    let elsewhere = Machine::factory()
        .recycle(&p.other_shop)
        .create()
        .await
        .unwrap();
    let goods = p.line(&p.detergent, 1).await;
    let wash = p.line(&p.wash, 1).await;
    let key = submit_key(&app, &p.owner, &p).await;
    for machine in [None, Some(p.dryer.id), Some(retired.id), Some(elsewhere.id)] {
        let line = Line {
            machine,
            ..wash.clone()
        };
        let form = sale_form(&key, None, &[goods.clone(), line]);
        let page = record_page(&app, &p.owner, &p, &shift, form).await;
        assert!(line_error(&page, "lines.1.machine_id").is_some());
        assert!(line_error(&page, "lines.0.machine_id").is_none());
    }
    // Goods name no machine.
    let on_washer = Line {
        machine: Some(p.washer.id),
        ..goods.clone()
    };
    let page = record_page(
        &app,
        &p.owner,
        &p,
        &shift,
        sale_form(&key, None, &[on_washer]),
    )
    .await;
    assert!(line_error(&page, "lines.0.machine_id").is_some());
    assert_eq!(count("sales").await, 0);

    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .has_count("machines", 2);
    sell(&app, &p.owner, &p, &shift, None, &[goods, wash]).await;
}
