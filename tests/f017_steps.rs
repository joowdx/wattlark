//! 017 US1 on the web: an order goes into a running machine only with an answer.

use crate::f017_common;

use app::models::{AuditEntry, ChainStatus, MachineKind, QueueStep, Running};
use app::services::AuditGate;
use app::services::order_replay::{RunState, Stage};
use f017_common::f014::f003::ledger::run as sql;
use f017_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;

const WASHER: MachineKind = MachineKind::Washer;

fn asks(page: &AssertablePage, machine: &str) {
    page.equals("errors._code", "machine_running")
        .equals("errors.machine_id", format!("{machine} is running."));
}

#[laravel::test]
async fn f017_as1_2_a_free_machine_takes_the_order_at_once(app: Application) {
    let f = floor(&app).await;
    f.free(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    assert_eq!(entries(&order).await[0].running, None);
    assert_eq!(f.stage(&order).await, Stage::Washing);
}

#[laravel::test]
async fn f017_as1_3_a_running_machine_asks_first(app: Application) {
    let f = floor(&app).await;
    f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    let page = f.mark(&order, &[put_in(wash(1), &f.washer2)]).await;
    asks(&page, "Washer 2");
    assert_eq!(entries(&order).await.len(), 0);
    assert_eq!(f.stage(&order).await, Stage::ToWash);

    f.marked(&order, &[said(put_in(wash(1), &f.washer2), "stopped")])
        .await;
    assert_eq!(entries(&order).await[0].running, Some(Running::Stopped));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f017_as1_4_already_in_it_is_kept_with_the_step_and_in_the_history(app: Application) {
    let f = floor(&app).await;
    f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[said(put_in(wash(1), &f.washer2), "in_it")])
        .await;

    assert_eq!(f.stage(&order).await, Stage::Washing);
    let step = entries(&order).await.remove(0);
    assert_eq!(step.running, Some(Running::InIt));
    let entry = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(step.id))
        .first_or_fail()
        .await
        .unwrap();
    assert!(
        entry.data.contains(r#""running":"in_it""#),
        "{}",
        entry.data
    );
    assert_history_agrees().await;

    // Somebody changes the answer past the app.
    sql("DROP TRIGGER queue_entries_no_update").await.unwrap();
    sql("UPDATE queue_entries SET running = 'stopped'")
        .await
        .unwrap();
    let verdict = AuditGate::new(true).verify().await.unwrap();
    let first_bad_id = entry.id;
    assert_eq!(verdict, ChainStatus::Broken { first_bad_id });
}

#[laravel::test]
async fn f017_as1_4_only_putting_in_and_moving_take_an_answer(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    for step in [
        on("take_out", wash(1)),
        on("still_in", wash(1)),
        step("packed"),
    ] {
        let page = f.mark(&order, &[said(step, "in_it")]).await;
        page.has("errors.running");
    }
    assert_eq!(entries(&order).await.len(), 1);
}

#[laravel::test]
async fn f017_as1_4_an_answer_for_a_machine_that_does_not_run_is_kept(app: Application) {
    let f = floor(&app).await;
    f.free(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[said(put_in(wash(1), &f.washer2), "stopped")])
        .await;
    assert_eq!(entries(&order).await[0].running, Some(Running::Stopped));
}

/// Ben's order is in the running washer; Ana's goes in with `others` and `running`. Whether Ben's is
/// in it still.
async fn with_bens_in_it(app: &Application, others: &str, running: &str) -> bool {
    let f = floor(app).await;
    let on = f.free(&f.washer2).await;
    let ben = f.sell(1, 0, Some("Ben")).await;
    let ana = f.sell(1, 0, Some("Ana")).await;
    f.marked(&ben, &[put_in(wash(1), &f.washer2)]).await;
    on.starts(f.now()).await;
    f.wait(MIN);

    // Asked about the machine before the order in it, whatever was said about that one.
    let step = put_in(wash(1), &f.washer2);
    asks(&f.mark(&ana, std::slice::from_ref(&step)).await, "Washer 2");
    let half = answered(step.clone(), others);
    asks(&f.mark(&ana, std::slice::from_ref(&half)).await, "Washer 2");
    let page = f.mark(&ana, &[said(step, running)]).await;
    page.equals("errors._code", "machine_taken");

    f.marked(&ana, &[said(half, running)]).await;
    assert_eq!(f.stage(&ana).await, Stage::Washing);
    assert_history_agrees().await;
    let bens = f.state(&ben).await.now;
    bens.run(run(WASHER, 1)).unwrap().state == RunState::In
}

#[laravel::test]
async fn f017_as1_5_both_are_in_the_running_machine(app: Application) {
    assert!(with_bens_in_it(&app, "together", "in_it").await);
}

#[laravel::test]
async fn f017_as1_5_it_has_stopped_and_the_other_order_was_taken_out(app: Application) {
    assert!(!with_bens_in_it(&app, "taken_out", "stopped").await);
}

#[laravel::test]
async fn f017_as1_7_the_machine_starts_after_the_list_was_read(app: Application) {
    let f = floor(&app).await;
    let on = f.free(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.page()
        .await
        .equals("machines.1.name", "Washer 2")
        .equals("machines.1.status.code", "idle");
    on.starts(f.now()).await;
    let page = f.mark(&order, &[put_in(wash(1), &f.washer2)]).await;
    asks(&page, "Washer 2");
    page.equals("machines.1.status.code", "running");
}

#[laravel::test]
async fn f017_as1_9_moving_to_a_running_machine_asks_the_same(app: Application) {
    let f = floor(&app).await;
    f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let to_washer_2 = moved(wash(1), &f.washer2);
    asks(
        &f.mark(&order, std::slice::from_ref(&to_washer_2)).await,
        "Washer 2",
    );
    f.marked(&order, &[said(to_washer_2, "stopped")]).await;
    let step = entries(&order).await.pop().unwrap();
    assert_eq!(
        (step.step, step.running),
        (QueueStep::Move, Some(Running::Stopped))
    );
}

#[laravel::test]
async fn f017_as1_3_nothing_is_asked_when_nobody_knows(app: Application) {
    let f = floor(&app).await;
    // A cycle, but no meter on the machine any more.
    f.starts(&f.p.washer).await;
    let (offline, _) = f.running(&f.washer2).await;
    offline.goes_offline(&app, f.now()).await;
    let order = f.sell(2, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    f.marked(&order, &[put_in(wash(2), &f.washer2)]).await;
}

#[laravel::test]
async fn f017_as1_3_a_second_load_of_the_same_order_asks_too(app: Application) {
    let f = floor(&app).await;
    let on = f.free(&f.washer2).await;
    let order = f.sell(2, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    on.starts(f.now()).await;
    f.wait(MIN);
    let second = put_in(wash(2), &f.washer2);
    asks(
        &f.mark(&order, std::slice::from_ref(&second)).await,
        "Washer 2",
    );
    f.marked(&order, &[said(second, "in_it")]).await;
}

#[laravel::test]
async fn f017_as1_3_each_step_of_a_save_is_checked_by_itself(app: Application) {
    let f = floor(&app).await;
    f.free(&f.p.washer).await;
    f.running(&f.washer2).await;
    let order = f.sell(2, 0, None).await;
    let (first, second) = (put_in(wash(1), &f.p.washer), put_in(wash(2), &f.washer2));
    let page = f.mark(&order, &[first.clone(), second.clone()]).await;
    asks(&page, "Washer 2");
    assert_eq!(entries(&order).await.len(), 0, "all or none");
    f.marked(&order, &[first, said(second, "in_it")]).await;
}

#[laravel::test]
async fn f017_as1_3_packed_tells_where_a_load_was_and_asks_nothing(app: Application) {
    let f = floor(&app).await;
    f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    let was_in = answered(put_in(wash(1), &f.washer2), "together");
    f.marked(&order, &[was_in, step("packed")]).await;
    assert_eq!(f.stage(&order).await, Stage::Ready);
}
