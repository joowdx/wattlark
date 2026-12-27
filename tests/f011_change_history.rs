//! The change history as the mock-up shows it (005 AS5-3, 011 SC-009): people by name, amounts as
//! money, and no raw times, ids or codes.

use crate::f003_common;

use app::models::{QueueStep, Running};
use f003_common::{Pos, open_shift, phone, pos, queue, sell, voids};
use laravel::testing::prelude::*;

/// Who and what of each entry, newest first.
async fn history(app: &Application, p: &Pos) -> Vec<(String, String)> {
    let page = app
        .get("/system")
        .acting_as(&p.owner)
        .await
        .assert_inertia();
    let rows = page.prop("history").and_then(|h| h.as_array()).unwrap();
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_owned();
    rows.iter()
        .map(|r| (text(&r["who"]), text(&r["what"])))
        .collect()
}

#[laravel::test]
async fn f005_as5_3_the_history_reads_in_the_owners_words(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.detergent, 2).await, p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ana, &p, &shift, None, &lines).await;
    phone::request_void(&p.ana, &sale, "Customer changed their mind")
        .await
        .unwrap();
    queue::put_in(&sale, p.washer.id, app::support::now_ms()).await;
    let request = voids::latest_request(&sale).await;
    voids::decide(&app, &p, &request, "reject", "").await;

    let rows = history(&app, &p).await;
    let starts = [
        "Void #",
        "Order step #",
        "Void #",
        "Order #",
        "Sale #",
        "Shift #",
    ];
    let says = [
        "rejected",
        "recorded — machine: washer; number: 1; step: put in",
        "requested — reason: Customer changed their mind",
        "added — dries: 0; number: 1; washes: 1",
        "recorded — items: 2 × Detergent, 1 × Wash; payment: cash; total: ₱90.00",
        "opened — float: ₱500.00",
    ];
    for (i, (who, what)) in rows.iter().take(6).enumerate() {
        assert_eq!(who, if i == 0 { "owner" } else { "ana" });
        assert!(what.starts_with(starts[i]), "{what}");
        assert!(what.ends_with(says[i]), "{what}");
    }
}

/// What was said about a machine that ran (017), in the words of the question.
#[laravel::test]
async fn f017_fr009_a_step_on_a_running_machine_reads_in_the_owners_words(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 2).await];
    let sale = sell(&app, &p.ana, &p, &shift, None, &lines).await;
    let order = queue::order_of(&sale).await;
    for (no, running) in [(1, Running::InIt), (2, Running::Stopped)] {
        let step = queue::Step {
            run: Some((p.washer.kind, no)),
            machine: Some(p.washer.id),
            running: Some(running),
            ..queue::Step::new(QueueStep::PutIn)
        };
        step.save(&sale, &order, app::support::now_ms()).await;
    }

    let rows = history(&app, &p).await;
    let says = [
        "recorded — machine: washer; number: 2; said: it has stopped; step: put in",
        "recorded — machine: washer; number: 1; said: already in it; step: put in",
    ];
    for ((_, what), says) in rows.iter().zip(says) {
        assert!(what.ends_with(says), "{what}");
    }
}
