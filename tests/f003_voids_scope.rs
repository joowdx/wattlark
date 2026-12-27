//! 003 AS1-5 with a voided sale and AS3-6 to AS3-8: who may void what, approvals after the
//! close, and the owner's count of what is waiting. Attendants work from the shop's phone (010
//! FR-023).

use crate::f003_common;

use app::models::{AuditEntry, Outcome, Sale, Shift, VoidDecision};
use f003_common::voids::*;
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

/// Ana closes `shift` from the phone.
async fn close(p: &Pos, shift: &Shift, counted_minor: i64) {
    phone::close(&p.ana, shift, counted_minor).await.unwrap();
}

#[laravel::test]
async fn f003_as1_5_an_approved_void_leaves_expected_cash(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    // Cash sales of 1,240.00, one of them the voided 60.00; GCash 300.00.
    let mut mistake = None;
    for (item, n) in [(&p.wash, 10), (&p.dry, 8), (&p.wash, 3), (&p.wash, 1)] {
        let lines = [p.line(item, n).await];
        mistake = Some(sell(&app, &p.ana, &p, &shift, None, &lines).await);
    }
    let gcash = [p.line(&p.dry, 6).await];
    sell(&app, &p.ana, &p, &shift, Some("GC20261206"), &gcash).await;
    let mistake = mistake.unwrap();
    phone::request_void(&p.ana, &mistake, "rang up twice")
        .await
        .unwrap();
    decide(&app, &p, &latest_request(&mistake).await, "approve", "").await;

    close(&p, &shift, 170_000).await;
    let closed = Shift::find(shift.id).await.unwrap().unwrap();
    assert_eq!(
        (
            closed.expected_minor,
            closing_total(&closed, "GCash").await,
            closed.counted_minor
        ),
        (Some(168_000), 30_000, Some(170_000))
    );
    let totals = Shift::totals(std::slice::from_ref(&closed)).await.unwrap();
    let totals = &totals[&shift.id];
    assert_eq!(
        (
            totals.cash_minor,
            totals.voided_minor,
            totals.difference_minor
        ),
        (118_000, 6_000, Some(2_000))
    );
    assert_eq!(totals.adjustment(), None);
}

#[laravel::test]
async fn f003_as3_6_attendants_void_only_in_their_open_shift(app: Application) {
    let p = pos().await;
    let anas = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ana, &p, &anas, None, &lines).await;
    close(&p, &anas, 56_000).await;

    // Her own sale, once her shift is closed.
    let refused = phone::request_void(&p.ana, &sale, "wrong item").await;
    assert_eq!(phone::status(refused), 404);
    // Another attendant's sale, and another shop's attendant.
    let bens = open_shift(&app, &p.ben, &p).await;
    let bens_sale = sell(&app, &p.ben, &p, &bens, None, &lines).await;
    for user in [&p.ana, &p.stranger] {
        let refused = phone::request_void(user, &bens_sale, "wrong item").await;
        assert_eq!(phone::status(refused), 404);
    }
    assert_eq!(count("void_requests").await, 0);
    // Ben, in his own open shift, may.
    phone::request_void(&p.ben, &bens_sale, "wrong item")
        .await
        .unwrap();
    assert_eq!(count("void_requests").await, 1);
}

#[laravel::test]
async fn f003_as3_6_the_owner_voids_any_sale_directly(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ana, &p, &shift, None, &lines).await;
    close(&p, &shift, 56_000).await;

    request_void(&app, &p.owner, &p, &sale, "customer refunded")
        .await
        .assert_redirect_to(p.counter());
    let request = latest_request(&sale).await;
    let decision = VoidDecision::query().first().await.unwrap().unwrap();
    assert_eq!(
        (request.requested_by, decision.request_id, decision.outcome),
        (p.owner.id, request.id, Outcome::Approve)
    );
    assert_eq!(decision.decided_by, p.owner.id);
    for (id, action) in [(request.id, "request"), (decision.id, "approve")] {
        let entry = AuditEntry::query()
            .filter(AuditEntry::entity_id.eq(id))
            .first()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            (entry.entity.as_str(), entry.action.as_str()),
            ("void", action)
        );
    }
    // The close stays as counted; the void shows as an adjustment beside it.
    let closed = Shift::find(shift.id).await.unwrap().unwrap();
    assert_eq!(closed.expected_minor, Some(56_000));
    let totals = Shift::totals(std::slice::from_ref(&closed)).await.unwrap();
    let totals = &totals[&shift.id];
    assert_eq!(totals.adjustment().map(|a| a.voided_minor), Some(6_000));
}

#[laravel::test]
async fn f003_as3_7_an_approval_after_close_is_an_adjustment(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ana, &p, &shift, None, &lines).await;
    phone::request_void(&p.ana, &sale, "wrong item")
        .await
        .unwrap();
    let request = latest_request(&sale).await;
    close(&p, &shift, 56_000).await;

    let close_entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(shift.id))
        .order_by(AuditEntry::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(close_entry.data_json()["pending"], json!([request.id]));
    assert_eq!(close_entry.data_json()["expected_minor"], json!(56_000));

    decide(&app, &p, &request, "approve", "").await;
    let closed = Shift::find(shift.id).await.unwrap().unwrap();
    assert_eq!(
        (closed.expected_minor, closed.counted_minor),
        (Some(56_000), Some(56_000)),
        "the close is never changed"
    );
    let totals = Shift::totals(std::slice::from_ref(&closed)).await.unwrap();
    let totals = &totals[&shift.id];
    assert_eq!(
        (
            totals.adjustment().map(|a| a.voided_minor),
            totals.difference_minor,
        ),
        (Some(6_000), Some(0))
    );
    app.get(p.voids())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .component("VoidRequests")
        .equals("requests.0.id", json!(request.id))
        .equals("requests.0.shift_id", json!(shift.id))
        .equals("requests.0.after_close", true)
        .equals("requests.0.sale.state", "voided");
}

#[laravel::test]
async fn f003_as3_8_the_owner_sees_the_pending_count(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let first = sell(&app, &p.ana, &p, &shift, None, &lines).await;
    let second = sell(&app, &p.ana, &p, &shift, None, &lines).await;
    for sale in [&first, &second] {
        phone::request_void(&p.ana, sale, "wrong item")
            .await
            .unwrap();
    }
    decide(&app, &p, &latest_request(&second).await, "reject", "").await;

    let pending = |n: Option<i64>| {
        let p = &p;
        let app = &app;
        async move {
            app.get(p.path("/status"))
                .acting_as(&p.owner)
                .await
                .assert_inertia()
                .equals("pendingVoids", json!(n));
        }
    };
    pending(Some(1)).await;
    // An attendant has no web screen to show it on (010 FR-023).
    app.get(p.counter())
        .acting_as(&p.ana)
        .await
        .assert_status(403);

    // The list puts the waiting one first, and still answers it once ana is disabled.
    let list = p.voids();
    app.patch(format!("/users/{}", p.ana.id))
        .acting_as(&p.owner)
        .from(&p.path("/attendants"))
        .form([("enabled", "0")])
        .await;
    app.get(&list)
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .has_count("requests", 2)
        .equals("requests.0.sale.id", json!(first.id))
        .equals("requests.0.requested_by", "ana")
        .equals("requests.0.decision", json!(null))
        .equals("requests.1.decision.outcome", "reject");
    decide(&app, &p, &latest_request(&first).await, "approve", "")
        .await
        .assert_redirect_to(&list);
    pending(Some(0)).await;
    assert!(Sale::find(first.id).await.unwrap().is_some());
}
