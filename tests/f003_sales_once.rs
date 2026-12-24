//! 003 AS1-8, SC-005, SC-006 and FR-021: a sale is stored once however often it is sent, every
//! machine-service line names exactly one machine of its kind, and nothing is recorded while the
//! change history is broken.

mod f003_common;

use app::models::{AuditEntry, ItemKind, Machine, MachineKind, SaleLine, Shift};
use app::services::AuditGate;
use f003_common::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f003_as1_8_a_double_tap_stores_one_sale(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let key = submit_key(&app, &p.owner, &p).await;
    let (a, b) = tokio::join!(
        record(&app, &p.owner, &p, &shift, sale_form(&key, None, &lines)),
        record(&app, &p.owner, &p, &shift, sale_form(&key, None, &lines)),
    );
    a.assert_redirect_to(p.counter());
    b.assert_redirect_to(p.counter());
    assert_eq!(count("sales").await, 1);
    assert_eq!(count("sale_lines").await, 1);
}

#[laravel::test]
async fn f003_sc005_a_retried_submission_stores_one_sale(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await, p.line(&p.detergent, 1).await];
    let key = submit_key(&app, &p.owner, &p).await;
    // The first answer is lost on the way back; the phone sends it again.
    let _lost = record(&app, &p.owner, &p, &shift, sale_form(&key, None, &lines)).await;
    let retry = record(&app, &p.owner, &p, &shift, sale_form(&key, None, &lines)).await;
    retry.assert_redirect_to(p.counter());
    app.get(p.counter())
        .acting_as(&p.owner)
        .with_cookies_from(&retry)
        .await
        .assert_inertia()
        .flash("success", "Recorded ₱75.00 in ana's shift.")
        .has_count("sales", 1);
    assert_eq!(count("sales").await, 1);
    assert_eq!(
        AuditEntry::query()
            .filter(AuditEntry::entity.eq("sale".to_owned()))
            .count()
            .await
            .unwrap(),
        1
    );
}

#[laravel::test]
async fn f003_sc006_every_machine_line_names_one_machine(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let items = [&p.wash, &p.dry, &p.detergent];
    let mut seed = 7_u64;
    let mut next = |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % n
    };
    for _ in 0..25 {
        let mut lines = Vec::new();
        for _ in 0..=next(3) {
            let item = items[next(3) as usize];
            lines.push(p.line(item, 1 + next(4) as i64).await);
        }
        sell(&app, &p.owner, &p, &shift, None, &lines).await;
    }

    let machines = Machine::query().get().await.unwrap();
    let lines = SaleLine::query().get().await.unwrap();
    assert!(lines.len() >= 25);
    for line in lines {
        let kind = line
            .machine_id
            .map(|id| machines.iter().find(|m| m.id == id).unwrap().kind);
        let expected = match line.item_kind {
            ItemKind::Washer => Some(MachineKind::Washer),
            ItemKind::Dryer => Some(MachineKind::Dryer),
            ItemKind::Product | ItemKind::Service => None,
        };
        assert_eq!(
            kind, expected,
            "line {} of sale {}",
            line.line_no, line.sale_id
        );
    }
}

#[laravel::test]
async fn f003_as1_1_sales_stop_while_history_is_broken(app: Application) {
    let p = pos().await;
    let now = app::support::now_ms();
    let shift = create!(Shift {
        shop_id: p.shop.id,
        opened_by: p.ana.id,
        opened_ms: now,
        opened_arrived_ms: now,
        opened_certain: true,
        float_minor: 0,
    })
    .await
    .unwrap();
    app.swap(AuditGate::new(false));

    app.get(p.counter())
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals("recording_stopped", true);
    let line = p.line(&p.detergent, 1).await;
    record_page(&app, &p.owner, &p, &shift, sale_form("k1", None, &[line]))
        .await
        .equals("errors._code", "audit_broken");
    app.post(format!("/shifts/{}/closing", shift.id))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("counted", "0")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors._code", "audit_broken");
    assert_eq!(count("sales").await, 0);
    assert!(Shift::find(shift.id).await.unwrap().unwrap().is_open());
}
