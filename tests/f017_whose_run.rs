//! 017 AS1-6: after "it has stopped", which of its machine's cycles are an order's (research R4).

use crate::f017_common;

use app::models::Order;
use app::services::PollState;
use f017_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// How long a stopped machine can still look like running: `abandon_quiet_ms` of its profile.
const QUIET: i64 = 10 * MIN;

/// Washer 2 runs, or looks like it, and a wash was put in it with what was said about that.
struct Load<'a> {
    f: Floor<'a>,
    order: Order,
    on: Metered,
    old: i64,
    put_in_ms: i64,
}

impl<'a> Load<'a> {
    async fn after(app: &'a Application, running: &str) -> Self {
        let f = floor(app).await;
        let (on, old) = f.running(&f.washer2).await;
        let order = f.sell(1, 0, None).await;
        let step = said(put_in(wash(1), &f.washer2), running);
        f.marked(&order, &[step]).await;
        Self {
            // A second passes after each save.
            put_in_ms: f.now() - SEC,
            f,
            order,
            on,
            old,
        }
    }

    async fn page(&self) -> AssertablePage {
        self.f.page().await
    }
}

/// When the work on the first order's wash ended, whether its machine started again since, and until
/// when the run that was going may still show.
fn shows(page: &AssertablePage, finished: Option<i64>, again: bool, old_until: Option<i64>) {
    page.equals("orders.0.runs.0.finished_ms", json!(finished))
        .equals("orders.0.runs.0.again", again)
        .equals("orders.0.runs.0.old_run_until_ms", json!(old_until));
}

#[laravel::test]
async fn f017_as1_6_the_run_that_was_going_is_not_the_orders(app: Application) {
    let l = Load::after(&app, "stopped").await;
    let until = l.put_in_ms + QUIET;
    shows(&l.page().await, None, false, Some(until));

    // It ends, dated to when it went quiet; the next start is the order's.
    l.f.wait(4 * MIN);
    l.on.ends(l.old, l.put_in_ms - 2 * MIN).await;
    shows(&l.page().await, None, false, None);
    let next = l.on.starts(l.f.now()).await;
    shows(&l.page().await, None, false, None);
    l.f.wait(30 * MIN);
    l.on.ends(next, l.f.now()).await;
    shows(&l.page().await, Some(l.f.now()), false, None);

    // And only the one after that is a second one.
    l.f.wait(MIN);
    l.on.starts(l.f.now()).await;
    let second = l.page().await;
    second.equals("orders.0.runs.0.again", true);
}

/// A door that was opened, or a lamp that went out: the old cycle can end after the answer.
#[laravel::test]
async fn f017_as1_6_an_old_run_that_ends_a_little_later_is_no_first_start(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.on.ends(l.old, l.put_in_ms + 2 * MIN).await;
    l.f.wait(5 * MIN);
    shows(&l.page().await, None, false, None);
    let next = l.on.starts(l.f.now()).await;
    shows(&l.page().await, None, false, None);
    l.f.wait(30 * MIN);
    l.on.ends(next, l.f.now()).await;
    shows(&l.page().await, Some(l.f.now()), false, None);
}

/// Started again so soon that the start joined the old cycle.
#[laravel::test]
async fn f017_as1_6_a_run_that_goes_on_is_the_orders(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.f.wait(QUIET + MIN);
    // The time has passed, so from now on it shows as running.
    shows(&l.page().await, None, false, Some(l.put_in_ms + QUIET));
    l.f.wait(30 * MIN);
    l.on.ends(l.old, l.f.now()).await;
    let ended = l.f.now();
    shows(&l.page().await, Some(ended), false, None);
    l.f.wait(MIN);
    l.on.starts(l.f.now()).await;
    let second = l.page().await;
    second.equals("orders.0.runs.0.again", true);
}

#[laravel::test]
async fn f017_as1_6_already_in_it_keeps_the_run_that_was_going(app: Application) {
    let l = Load::after(&app, "in_it").await;
    shows(&l.page().await, None, false, None);
    l.f.wait(MIN);
    l.on.ends(l.old, l.f.now()).await;
    shows(&l.page().await, Some(l.f.now()), false, None);
}

/// The clothes had just finished, and the meter tells so only after it was quiet for a while.
#[laravel::test]
async fn f017_as1_6_already_in_it_is_also_the_run_that_had_just_ended(app: Application) {
    let l = Load::after(&app, "in_it").await;
    l.f.wait(4 * MIN);
    let ended = l.put_in_ms - MIN;
    l.on.ends(l.old, ended).await;
    shows(&l.page().await, Some(ended), false, None);
    l.on.starts(l.f.now()).await;
    shows(&l.page().await, Some(ended), true, None);

    // Then it was put on once more for the same clothes.
    l.f.wait(MIN);
    l.f.marked(&l.order, &[on("still_in", wash(1))]).await;
    shows(&l.page().await, None, false, None);
}

/// The first order's answer is still true: the run that was going then is nobody's who came after it.
#[laravel::test]
async fn f017_as1_5_both_are_in_it_after_it_had_stopped_is_the_next_run(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.f.wait(MIN);
    let second = l.f.sell(1, 0, None).await;
    l.f.marked(&second, &[both_in(&l.f)]).await;
    let until = Some(l.put_in_ms + QUIET);
    both_show(&l.page().await, None, until);

    l.f.wait(MIN);
    l.on.ends(l.old, l.put_in_ms - 2 * MIN).await;
    let next = l.on.starts(l.f.now()).await;
    both_show(&l.page().await, None, None);
    // Also once the first one is out of it.
    l.f.wait(30 * MIN);
    l.on.ends(next, l.f.now()).await;
    let ended = l.f.now();
    both_show(&l.page().await, Some(ended), None);
    l.f.marked(&l.order, &[on("take_out", wash(1))]).await;
    let page = l.page().await;
    page.equals("orders.1.runs.0.finished_ms", ended)
        .equals("orders.1.runs.0.again", false);
}

/// Its order leaves the queue; what was said about the machine stays true.
#[laravel::test]
async fn f017_as1_5_both_are_in_it_stays_so_after_the_first_one_is_released(app: Application) {
    let l = Load::after(&app, "stopped").await;
    let second = l.f.sell(1, 1, None).await;
    l.f.marked(&second, &[both_in(&l.f)]).await;
    l.f.wait(MIN);
    l.on.ends(l.old, l.put_in_ms - MIN).await;
    let next = l.on.starts(l.f.now()).await;
    l.f.wait(40 * MIN);
    let ended = l.f.now();
    l.on.ends(next, ended).await;

    let given = [json!({ "step": "packed" }), json!({ "step": "released" })];
    l.f.marked(&l.order, &given).await;
    let page = l.page().await;
    page.equals("orders.0.number", second.number);
    shows(&page, Some(ended), false, None);
}

/// Nobody is in it any more by who said that it had stopped, and these clothes were in that run.
#[laravel::test]
async fn f017_as1_4_already_in_it_counts_after_a_stopped_of_who_is_out(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.f.marked(&l.order, &[on("take_out", wash(1))]).await;
    let second = l.f.sell(1, 0, None).await;
    let in_it = said(put_in(wash(1), &l.f.washer2), "in_it");
    l.f.marked(&second, &[in_it]).await;
    let ended = l.put_in_ms - MIN;
    l.f.wait(4 * MIN);
    l.on.ends(l.old, ended).await;
    let page = l.page().await;
    page.equals("orders.1.runs.0.finished_ms", ended)
        .equals("orders.1.runs.0.again", false);
    l.on.starts(l.f.now()).await;
    let page = l.page().await;
    page.equals("orders.1.runs.0.again", true);
}

fn both_in(f: &Floor<'_>) -> Value {
    answered(said(put_in(wash(1), &f.washer2), "in_it"), "together")
}

fn both_show(page: &AssertablePage, finished: Option<i64>, old_until: Option<i64>) {
    shows(page, finished, false, old_until);
    page.equals("orders.1.runs.0.finished_ms", json!(finished))
        .equals("orders.1.runs.0.again", false)
        .equals("orders.1.runs.0.old_run_until_ms", json!(old_until));
}

#[laravel::test]
async fn f017_as1_6_still_in_it_does_not_extend_the_time(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.f.wait(3 * MIN);
    l.f.marked(&l.order, &[on("still_in", wash(1))]).await;
    shows(&l.page().await, None, false, Some(l.put_in_ms + QUIET));
}

/// An order moved to a machine that had stopped is watched from then, not from its first machine.
#[laravel::test]
async fn f017_as1_9_a_move_counts_from_the_move(app: Application) {
    let f = floor(&app).await;
    let (on, old) = f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    let washer1 = &f.p.washer;
    f.marked(&order, &[put_in(wash(1), washer1)]).await;
    f.wait(MIN);
    // Between the two steps Washer 2 ended one run and started another.
    on.ends(old, f.now()).await;
    f.wait(MIN);
    let other = on.starts(f.now()).await;
    f.wait(20 * MIN);

    f.marked(&order, &[said(moved(wash(1), &f.washer2), "stopped")])
        .await;
    let until = f.now() - SEC + QUIET;
    shows(&f.page().await, None, false, Some(until));
    on.ends(other, f.now() - MIN).await;
    f.wait(MIN);
    on.starts(f.now()).await;
    shows(&f.page().await, None, false, None);
}

#[laravel::test]
async fn f017_as1_9_a_move_into_its_own_run_keeps_that_run(app: Application) {
    let f = floor(&app).await;
    let (on, old) = f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    f.wait(MIN);
    on.ends(old, f.now()).await;
    f.wait(MIN);
    let own = on.starts(f.now()).await;
    f.wait(2 * MIN);
    f.marked(&order, &[said(moved(wash(1), &f.washer2), "in_it")])
        .await;
    shows(&f.page().await, None, false, None);
    f.wait(30 * MIN);
    on.ends(own, f.now()).await;
    shows(&f.page().await, Some(f.now()), false, None);
}

#[laravel::test]
async fn f017_as1_9_a_move_into_its_own_run_that_had_just_ended_keeps_that_run(app: Application) {
    let f = floor(&app).await;
    let (on, old) = f.running(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    f.wait(MIN);
    on.ends(old, f.now()).await;
    f.wait(MIN);
    let own = on.starts(f.now()).await;
    f.wait(5 * MIN);
    let ended = f.now() - MIN;
    f.marked(&order, &[said(moved(wash(1), &f.washer2), "in_it")])
        .await;
    f.wait(4 * MIN);
    on.ends(own, ended).await;
    shows(&f.page().await, Some(ended), false, None);
    on.starts(f.now()).await;
    shows(&f.page().await, Some(ended), true, None);
}

#[laravel::test]
async fn f017_as1_9_moved_back_from_a_run_it_has_its_own(app: Application) {
    moved_back(&app, "in_it").await;
}

#[laravel::test]
async fn f017_as1_9_moved_back_from_a_stopped_machine_it_has_its_own(app: Application) {
    moved_back(&app, "stopped").await;
}

/// It never was in Washer 2: what was said there does not count in Washer 1.
async fn moved_back(app: &Application, answer: &str) {
    let f = floor(app).await;
    f.running(&f.washer2).await;
    let on = f.free(&f.p.washer).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    let own = on.starts(f.now()).await;
    f.wait(40 * MIN);
    let ended = f.now();
    on.ends(own, ended).await;
    f.wait(20 * MIN);

    let wrong = said(moved(wash(1), &f.washer2), answer);
    f.marked(&order, &[wrong]).await;
    f.marked(&order, &[moved(wash(1), &f.p.washer)]).await;
    shows(&f.page().await, Some(ended), false, None);
}

/// Moved by mistake and back, with no question asked: what was said when it first went in stays.
#[laravel::test]
async fn f017_as1_9_moved_away_and_back_keeps_what_was_said(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.on.ends(l.old, l.put_in_ms + MIN).await;
    l.f.wait(5 * MIN);
    let own = l.on.starts(l.f.now()).await;
    l.f.wait(40 * MIN);
    let ended = l.f.now();
    l.on.ends(own, ended).await;
    l.f.wait(15 * MIN);
    shows(&l.page().await, Some(ended), false, None);

    for machine in [&l.f.p.washer, &l.f.washer2] {
        l.f.marked(&l.order, &[moved(wash(1), machine)]).await;
    }
    shows(&l.page().await, Some(ended), false, None);
}

/// The run that had just ended when they went in is theirs, also after they were somewhere else.
#[laravel::test]
async fn f017_as1_9_moved_away_and_back_keeps_the_run_that_had_ended(app: Application) {
    let l = Load::after(&app, "in_it").await;
    let ended = l.put_in_ms - MIN;
    l.f.wait(5 * MIN);
    l.on.ends(l.old, ended).await;
    for machine in [&l.f.p.washer, &l.f.washer2] {
        l.f.marked(&l.order, &[moved(wash(1), machine)]).await;
    }
    shows(&l.page().await, Some(ended), false, None);
    l.f.wait(10 * MIN);
    l.on.starts(l.f.now()).await;
    shows(&l.page().await, Some(ended), true, None);
}

#[laravel::test]
async fn f017_as1_9_moved_away_and_back_it_is_in_the_run_it_was_moved_to(app: Application) {
    corrected(&app, "in_it").await;
}

#[laravel::test]
async fn f017_as1_9_moved_away_and_back_it_keeps_the_run_that_went_on_after_stopped(
    app: Application,
) {
    corrected(&app, "stopped").await;
}

/// Put in Washer 1 by mistake, then moved to Washer 2 with an answer, which still counts when it is
/// moved away and back: the runs that Washer 2 had before are nobody's here.
async fn corrected(app: &Application, answer: &str) {
    let f = floor(app).await;
    let on = f.free(&f.washer2).await;
    let before = on.starts(f.now() - 30 * MIN).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    f.wait(10 * MIN);
    on.ends(before, f.now()).await;
    f.wait(10 * MIN);
    let own = on.starts(f.now()).await;
    f.wait(10 * MIN);
    let to = said(moved(wash(1), &f.washer2), answer);
    f.marked(&order, &[to]).await;
    f.wait(30 * MIN);
    let ended = f.now();
    on.ends(own, ended).await;
    f.wait(10 * MIN);
    shows(&f.page().await, Some(ended), false, None);
    for machine in [&f.p.washer, &f.washer2] {
        f.marked(&order, &[moved(wash(1), machine)]).await;
    }
    shows(&f.page().await, Some(ended), false, None);
}

/// What was said while it was away is about a later run, and not about those it had here.
#[laravel::test]
async fn f017_as1_9_moved_back_what_had_ended_long_before_stays_its_own(app: Application) {
    let f = floor(&app).await;
    let on = f.free(&f.washer2).await;
    let order = f.sell(1, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.washer2)]).await;
    let own = on.starts(f.now()).await;
    f.wait(40 * MIN);
    let ended = f.now();
    on.ends(own, ended).await;
    // Clothes that nobody marked, taken out just before the next order's go in.
    f.wait(10 * MIN);
    let unmarked = on.starts(f.now()).await;
    f.wait(30 * MIN);
    let second = f.sell(1, 0, None).await;
    let stopped = said(put_in(wash(1), &f.washer2), "stopped");
    f.marked(&second, &[stopped]).await;
    on.ends(unmarked, f.now() - 2 * MIN).await;
    f.wait(2 * MIN);
    let next = on.starts(f.now()).await;
    f.wait(40 * MIN);
    on.ends(next, f.now()).await;
    let next_ended = f.now();
    f.wait(15 * MIN);
    shows(&f.page().await, Some(ended), true, None);

    let back = answered(moved(wash(1), &f.washer2), "together");
    for step in [moved(wash(1), &f.p.washer), back] {
        f.marked(&order, &[step]).await;
    }
    let page = f.page().await;
    shows(&page, Some(ended), true, None);
    page.equals("orders.1.runs.0.finished_ms", next_ended)
        .equals("orders.1.runs.0.again", false);
}

/// Each answer is about the run that was going when it was given.
#[laravel::test]
async fn f017_as1_9_moved_back_what_was_said_of_a_later_run_changes_nothing(app: Application) {
    let l = Load::after(&app, "stopped").await;
    l.on.ends(l.old, l.put_in_ms + MIN).await;
    l.f.wait(12 * MIN);
    let own = l.on.starts(l.f.now()).await;
    l.f.marked(&l.order, &[moved(wash(1), &l.f.p.washer)]).await;
    let second = l.f.sell(1, 0, None).await;
    let in_it = said(put_in(wash(1), &l.f.washer2), "in_it");
    l.f.marked(&second, &[in_it]).await;
    l.f.wait(40 * MIN);
    let ended = l.f.now();
    l.on.ends(own, ended).await;
    l.f.wait(15 * MIN);

    let back = answered(moved(wash(1), &l.f.washer2), "together");
    l.f.marked(&l.order, &[back]).await;
    both_show(&l.page().await, Some(ended), None);
}

/// "They are already in it", with the order's other wash.
#[laravel::test]
async fn f017_as1_6_the_second_wash_of_an_order_is_as_the_first(app: Application) {
    let f = floor(&app).await;
    let (on, old) = f.running(&f.washer2).await;
    let order = f.sell(2, 0, None).await;
    let first = said(put_in(wash(1), &f.washer2), "stopped");
    f.marked(&order, &[first]).await;
    let until = Some(f.now() - SEC + QUIET);
    let second = said(put_in(wash(2), &f.washer2), "in_it");
    f.marked(&order, &[second]).await;
    let washes_show = async |finished: Option<i64>, old_until: Option<i64>| {
        let page = f.page().await;
        shows(&page, finished, false, old_until);
        page.equals("orders.0.runs.1.finished_ms", json!(finished))
            .equals("orders.0.runs.1.again", false)
            .equals("orders.0.runs.1.old_run_until_ms", json!(old_until));
    };
    washes_show(None, until).await;

    on.ends(old, f.now() - 3 * MIN).await;
    f.wait(2 * MIN);
    let next = on.starts(f.now()).await;
    washes_show(None, None).await;
    f.wait(40 * MIN);
    on.ends(next, f.now()).await;
    washes_show(Some(f.now()), None).await;
}

/// A run that ended just before the one that had stopped is nobody's who came after it either.
#[laravel::test]
async fn f017_as1_5_both_are_in_it_takes_no_run_before_the_stopped_one(app: Application) {
    let f = floor(&app).await;
    let (on, old) = f.running(&f.washer2).await;
    on.ends(old, f.now() - 5 * MIN).await;
    let short = on.starts(f.now() - 2 * MIN).await;
    let order = f.sell(1, 0, None).await;
    let stopped = said(put_in(wash(1), &f.washer2), "stopped");
    f.marked(&order, &[stopped]).await;
    let second = f.sell(1, 0, None).await;
    f.marked(&second, &[both_in(&f)]).await;
    on.ends(short, f.now() - MIN).await;
    both_show(&f.page().await, None, None);
}

/// The meter was away when the first one's went in, so nobody was asked; the run had just ended.
#[laravel::test]
async fn f017_as1_5_both_are_in_it_is_as_it_is_for_the_one_that_was_in_it(app: Application) {
    let b = Both::in_a_run_that_had_ended(&app).await;
    both_show(&b.f.page().await, None, None);
    let ended = b.run_of(40 * MIN).await;
    both_show(&b.f.page().await, Some(ended), None);

    // Also when nothing of the first one is in the queue any more.
    let given = [step("packed"), step("released")];
    b.f.marked(&b.first, &given).await;
    let page = b.f.page().await;
    page.equals("orders.0.number", b.second.number);
    shows(&page, Some(ended), false, None);
}

/// "Still in it" about the first one says nothing of the second.
#[laravel::test]
async fn f017_as1_5_both_are_in_it_stays_so_when_one_is_still_in_it(app: Application) {
    let b = Both::in_a_run_that_had_ended(&app).await;
    let ended = b.run_of(40 * MIN).await;
    b.f.wait(MIN);
    b.on.starts(b.f.now()).await;
    b.f.wait(MIN);
    b.f.marked(&b.first, &[on("still_in", wash(1))]).await;
    let page = b.f.page().await;
    shows(&page, None, false, None);
    page.equals("orders.1.runs.0.finished_ms", ended)
        .equals("orders.1.runs.0.again", true);
}

struct Both<'a> {
    f: Floor<'a>,
    on: Metered,
    first: Order,
    second: Order,
}

impl<'a> Both<'a> {
    async fn in_a_run_that_had_ended(app: &'a Application) -> Self {
        let f = floor(app).await;
        let (on, old) = f.running(&f.washer2).await;
        on.goes_offline(app, f.now()).await;
        let ended = f.now();
        f.wait(40 * SEC);
        let first = f.sell(1, 0, None).await;
        f.marked(&first, &[put_in(wash(1), &f.washer2)]).await;
        on.is(app, PollState::Recording, None, f.now()).await;
        let second = f.sell(1, 0, None).await;
        f.marked(&second, &[both_in(&f)]).await;
        f.wait(5 * MIN);
        on.ends(old, ended).await;
        Self {
            f,
            on,
            first,
            second,
        }
    }

    /// Washer 2 runs for `ms` from now; returns when it ended.
    async fn run_of(&self, ms: i64) -> i64 {
        let started = self.on.starts(self.f.now()).await;
        self.f.wait(ms);
        self.on.ends(started, self.f.now()).await;
        self.f.now()
    }
}
