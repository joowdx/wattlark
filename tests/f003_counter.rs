//! 003 AS1-1 and AS1-5 to AS1-7: opening and closing a shift at the counter, one open shift per
//! shop. The browser counter is the owner's; attendants work from the shop's phone (010 FR-023).

mod f003_common;

use app::models::{AuditEntry, Sale, Shift};
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn now_ms() -> i64 {
    app::support::now_ms()
}

async fn last_entry(id: laravel::str::Uuid) -> AuditEntry {
    AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(id))
        .order_by(AuditEntry::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn f003_as1_1_opening_a_shift(app: Application) {
    let p = pos().await;
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("Counter")
        .equals("state", "closed")
        .equals("open_shift", json!(null))
        .equals("recording_stopped", false);

    let before = now_ms();
    let shift = open_shift(&app, &p.owner, &p).await;
    assert_eq!((shift.opened_by, shift.float_minor), (p.owner.id, 50_000));
    assert!((before..=now_ms()).contains(&shift.opened_ms));

    let entry = last_entry(shift.id).await;
    assert_eq!(
        (entry.entity.as_str(), entry.action.as_str()),
        ("shift", "open")
    );
    assert_eq!(
        entry.data_json(),
        json!({
            "opened_by": p.owner.id,
            "opened_ms": shift.opened_ms,
            "float_minor": 50_000,
            "opened_phone_id": null,
        })
    );

    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("state", "own_open")
        .equals("open_shift.attendant", "owner")
        .equals(
            "open_shift.float",
            json!({ "minor": 50_000, "text": "₱500.00" }),
        )
        .equals("open_shift.expected.minor", 50_000)
        .has_count("items", 3)
        .first("items", |i| {
            i.equals("name", "Detergent")
                .equals("kind", "service")
                .equals("price", json!({ "minor": 1_500, "text": "₱15.00" }))
                .etc()
        })
        .has_count("machines", 2)
        .first("machines", |m| {
            m.equals("name", "Dryer 1").equals("kind", "dryer").etc()
        })
        .has_count("sales", 0)
        .has("submit_key");
}

#[laravel::test]
async fn f003_as1_1_amounts_with_commas_are_refused(app: Application) {
    let p = pos().await;
    for bad in ["1,000.00", "-5", "abc", "", "1.234"] {
        app.post(p.path("/shifts"))
            .acting_as(&p.owner)
            .from(&p.counter())
            .form([("float", bad)])
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.float");
    }
    assert_eq!(count("shifts").await, 0);
    // An empty drawer is a float of zero.
    app.post(p.path("/shifts"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("float", "0")])
        .await
        .assert_redirect_to(p.counter());
    assert_eq!(count("shifts").await, 1);
}

#[laravel::test]
async fn f003_as1_5_closing_computes_expected_and_difference(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.owner, &p).await;
    let mut lines = vec![
        p.line(&p.wash, 10).await,
        p.line(&p.dry, 8).await,
        p.line(&p.wash, 3).await,
    ];
    for line in &lines {
        sell(&app, &p.owner, &p, &shift, None, std::slice::from_ref(line)).await;
    }
    lines = vec![p.line(&p.dry, 6).await];
    sell(&app, &p.owner, &p, &shift, Some("GC20261206"), &lines).await;

    let closing = format!("/shifts/{}/closing", shift.id);
    let r = app
        .post(&closing)
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("counted", "1700.00")])
        .await;
    r.assert_redirect_to(format!("/shifts/{}", shift.id));
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("shift.float.minor", 50_000)
        .equals(
            "shift.cash",
            json!({ "minor": 118_000, "text": "₱1,180.00" }),
        )
        .equals("shift.gcash.minor", 30_000)
        .equals(
            "shift.expected",
            json!({ "minor": 168_000, "text": "₱1,680.00" }),
        )
        .equals("shift.counted.minor", 170_000)
        .equals("shift.difference.minor", 2_000);

    let closed = Shift::find(shift.id).await.unwrap().unwrap();
    assert!(!closed.is_open());
    assert_eq!(
        (
            closed.closed_by,
            closed.counted_minor,
            closed.expected_minor,
            closed.gcash_minor
        ),
        (Some(p.owner.id), Some(170_000), Some(168_000), Some(30_000))
    );
    let entry = last_entry(shift.id).await;
    assert_eq!(entry.action, "close");
    assert_eq!(entry.data_json()["pending"], json!([]));
    assert_eq!(entry.data_json()["expected_minor"], json!(168_000));

    // No one records in it any more: the owner at the browser, an attendant from the phone.
    let sales = count("sales").await;
    record(&app, &p.owner, &p, &shift, sale_form("late", None, &lines))
        .await
        .assert_status(404);
    let late = phone::sell(&p.ana, &shift, "late-ana", None, &lines).await;
    assert_eq!(phone::status(late), 404);
    assert_eq!(count("sales").await, sales);
}

#[laravel::test]
async fn f003_as1_5_counted_cash_is_required(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.owner, &p).await;
    let closing = format!("/shifts/{}/closing", shift.id);
    for bad in ["", "1,700", "-1"] {
        app.post(&closing)
            .acting_as(&p.owner)
            .from(&p.counter())
            .form([("counted", bad)])
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.counted");
    }
    assert!(Shift::find(shift.id).await.unwrap().unwrap().is_open());

    // An attendant cannot close it from the phone.
    assert_eq!(phone::status(phone::close(&p.ben, &shift, 0).await), 404);

    // An empty drawer counts as zero; the owner lands on the shift.
    app.post(&closing)
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("counted", "0")])
        .await
        .assert_redirect_to(format!("/shifts/{}", shift.id));
    let closed = Shift::find(shift.id).await.unwrap().unwrap();
    assert_eq!(
        (closed.counted_minor, closed.closed_by),
        (Some(0), Some(p.owner.id))
    );
}

#[laravel::test]
async fn f003_as1_6_no_open_shift_means_no_sale(app: Application) {
    let p = pos().await;
    let earlier = Shift::factory()
        .recycle(&p.shop)
        .recycle(&p.ana)
        .closed(p.ana.id)
        .create()
        .await
        .unwrap();
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("state", "closed");
    let line = [p.line(&p.detergent, 1).await];
    record(&app, &p.owner, &p, &earlier, sale_form("k1", None, &line))
        .await
        .assert_status(404);
    let refused = phone::sell(&p.ana, &earlier, "k1", None, &line).await;
    assert_eq!(phone::status(refused), 404);

    // Nor in a shift that is someone else's.
    let bens = open_shift(&app, &p.ben, &p).await;
    let refused = phone::sell(&p.ana, &bens, "k2", None, &line).await;
    assert_eq!(phone::status(refused), 404);
    let refused = phone::sell(&p.stranger, &bens, "k3", None, &line).await;
    assert_eq!(phone::status(refused), 404);
    assert_eq!(Sale::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f003_as1_7_a_second_shift_is_refused_naming_who_has_it(app: Application) {
    let p = pos().await;
    let bens = open_shift(&app, &p.ben, &p).await;
    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("state", "other_open")
        .equals("open_shift.attendant", "ben")
        .equals("open_shift.opened_ms", bens.opened_ms)
        .has_count("sales", 0);

    app.post(p.path("/shifts"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("float", "100.00")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors._code", "shift_open")
        .satisfies("errors._form", |m: String| m.contains("ben"));
    let refused = phone::open(&p.ana, &p, 10_000).await.unwrap_err();
    assert_eq!(refused.status().as_u16(), 409);
    assert!(refused.to_string().contains("ben"), "{refused}");
    assert_eq!(count("shifts").await, 1);

    // The other shop's attendant opens their own shop's shift, not this one.
    assert_eq!(
        phone::status(phone::open(&p.stranger, &p, 10_000).await),
        404
    );
}
