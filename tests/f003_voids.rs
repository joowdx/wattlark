//! 003 AS3-1 to AS3-5: a void is a request and the owner's answer, both new entries. Only an
//! approved void takes a sale out of the totals. Attendants ask from the shop's phone (010 FR-023);
//! the owner sees the shift's page.

mod f003_common;

use app::models::{AuditEntry, Outcome, Sale, VoidDecision, VoidRequest};
use f003_common::voids::*;
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entries(id: laravel::str::Uuid) -> Vec<(String, String)> {
    AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(id))
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|e| (e.entity, e.action))
        .collect()
}

/// The owner's view of `sale`'s shift.
async fn shift_page(app: &Application, p: &Pos, sale: &Sale) -> laravel::inertia::AssertablePage {
    app.get(format!("/shifts/{}", sale.shift_id.unwrap()))
        .acting_as(&p.owner)
        .await
        .assert_inertia()
}

/// Ana's open shift with one cash Wash (60.00) in it.
async fn one_sale(app: &Application, p: &Pos) -> Sale {
    let shift = open_shift(app, &p.ana, p).await;
    let lines = [p.line(&p.wash, 1).await];
    sell(app, &p.ana, p, &shift, None, &lines).await
}

#[laravel::test]
async fn f003_as3_1_a_void_request_is_pending_and_still_counts(app: Application) {
    let p = pos().await;
    let sale = one_sale(&app, &p).await;
    let before = app::support::now_ms();
    phone::request_void(&p.ana, &sale, " rang up wash, was dry ")
        .await
        .unwrap();

    let request = latest_request(&sale).await;
    assert_eq!(
        (request.reason.as_str(), request.requested_by),
        ("rang up wash, was dry", p.ana.id)
    );
    assert!(request.ts_ms >= before);
    assert_eq!(
        entries(request.id).await,
        [("void".to_owned(), "request".to_owned())]
    );

    shift_page(&app, &p, &sale)
        .await
        .equals("sales.0.state", "void_pending")
        .equals("sales.0.voids.0.reason", "rang up wash, was dry")
        .equals("sales.0.voids.0.requested_by", "ana")
        .equals("sales.0.voids.0.decision", json!(null))
        .equals("sales.0.can_request_void", false)
        .equals("shift.cash.minor", 6_000)
        .equals("shift.expected.minor", 56_000)
        .equals("shift.pending_count", 1);
}

#[laravel::test]
async fn f003_as3_2_an_approval_takes_the_sale_out_of_totals(app: Application) {
    let p = pos().await;
    let sale = one_sale(&app, &p).await;
    phone::request_void(&p.ana, &sale, "wrong item")
        .await
        .unwrap();
    let request = latest_request(&sale).await;
    let before = app::support::now_ms();
    decide(&app, &p, &request, "approve", "")
        .await
        .assert_redirect_to(p.voids());

    let decision = VoidDecision::query().first().await.unwrap().unwrap();
    assert_eq!(
        (decision.request_id, decision.outcome, decision.decided_by),
        (request.id, Outcome::Approve, p.owner.id)
    );
    assert_eq!(decision.note, None);
    assert!(decision.ts_ms >= before);
    assert_eq!(
        entries(decision.id).await,
        [("void".to_owned(), "approve".to_owned())]
    );
    let original = Sale::find(sale.id).await.unwrap().unwrap();
    assert_eq!(original.total_minor, 6_000, "the sale itself is unchanged");

    shift_page(&app, &p, &sale)
        .await
        .equals("sales.0.state", "voided")
        .equals("sales.0.voids.0.decision.outcome", "approve")
        .equals("sales.0.voids.0.decision.by", "owner")
        .equals("shift.cash.minor", 0)
        .equals("shift.voided.minor", 6_000)
        .equals("shift.expected.minor", 50_000)
        .equals("shift.pending_count", 0);
}

#[laravel::test]
async fn f003_as3_2_a_second_decision_is_refused(app: Application) {
    let p = pos().await;
    let sale = one_sale(&app, &p).await;
    phone::request_void(&p.ana, &sale, "wrong item")
        .await
        .unwrap();
    let request = latest_request(&sale).await;
    decide(&app, &p, &request, "reject", "").await;
    app.post(format!("/void-requests/{}/decision", request.id))
        .acting_as(&p.owner)
        .from(&p.voids())
        .form([("outcome", "approve")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors._code", "decided");
    assert_eq!(count("void_decisions").await, 1);

    // Only the owner decides; owner screens are 403 to an attendant.
    let other = one_more_request(&p, &sale).await;
    app.post(format!("/void-requests/{}/decision", other.id))
        .acting_as(&p.ana)
        .form([("outcome", "approve")])
        .await
        .assert_status(403);
    assert_eq!(count("void_decisions").await, 1);
}

async fn one_more_request(p: &Pos, sale: &Sale) -> VoidRequest {
    phone::request_void(&p.ana, sale, "still wrong")
        .await
        .unwrap();
    latest_request(sale).await
}

#[laravel::test]
async fn f003_as3_3_a_rejection_keeps_the_sale_counting(app: Application) {
    let p = pos().await;
    let sale = one_sale(&app, &p).await;
    phone::request_void(&p.ana, &sale, "wrong item")
        .await
        .unwrap();
    let request = latest_request(&sale).await;
    decide(&app, &p, &request, "reject", "The customer did get a wash.")
        .await
        .assert_redirect_to(p.voids());

    let decision = VoidDecision::query().first().await.unwrap().unwrap();
    assert_eq!(decision.outcome, Outcome::Reject);
    assert_eq!(
        decision.note.as_deref(),
        Some("The customer did get a wash.")
    );
    assert_eq!(
        entries(decision.id).await,
        [("void".to_owned(), "reject".to_owned())]
    );
    shift_page(&app, &p, &sale)
        .await
        .equals("sales.0.state", "void_rejected")
        .equals("sales.0.voids.0.decision.outcome", "reject")
        .equals(
            "sales.0.voids.0.decision.note",
            "The customer did get a wash.",
        )
        .equals("sales.0.can_request_void", true)
        .equals("shift.cash.minor", 6_000)
        .equals("shift.voided.minor", 0);
}

#[laravel::test]
async fn f003_as3_4_a_reason_is_required(app: Application) {
    let p = pos().await;
    let sale = one_sale(&app, &p).await;
    for bad in ["", "   ", &"x".repeat(201)] {
        app.post(format!("/sales/{}/void-requests", sale.id))
            .acting_as(&p.owner)
            .from(&p.counter())
            .form([("reason", bad)])
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.reason");
    }
    assert_eq!(count("void_requests").await, 0);

    // A note longer than 200 characters is refused too.
    phone::request_void(&p.ana, &sale, "wrong item")
        .await
        .unwrap();
    let request = latest_request(&sale).await;
    app.post(format!("/void-requests/{}/decision", request.id))
        .acting_as(&p.owner)
        .from(&p.voids())
        .form([("outcome", "reject"), ("note", &"n".repeat(201))])
        .follow_redirects()
        .await
        .assert_inertia()
        .has("errors.note");
    assert_eq!(count("void_decisions").await, 0);
}

#[laravel::test]
async fn f003_as3_5_one_live_void_per_sale(app: Application) {
    let p = pos().await;
    let sale = one_sale(&app, &p).await;
    let again = async |p: &Pos| {
        app.post(format!("/sales/{}/void-requests", sale.id))
            .acting_as(&p.owner)
            .from(&p.counter())
            .form([("reason", "again")])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors._code", "void_live");
    };

    void(&p, &sale, None).await;
    again(&p).await;
    assert_eq!(count("void_requests").await, 1);

    // After a rejection a new request may be made; after an approval none.
    let rejected = latest_request(&sale).await;
    decide(&app, &p, &rejected, "reject", "").await;
    let second = one_more_request(&p, &sale).await;
    decide(&app, &p, &second, "approve", "").await;
    again(&p).await;
    assert_eq!(count("void_requests").await, 2);
}
