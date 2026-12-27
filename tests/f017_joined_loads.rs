//! 017 AS1-5, AS1-6 and AS1-9: clothes that joined others in a machine have its cycles as those had
//! them when they were joined, whatever comes of those later (research R4).

use crate::f017_common;

use app::models::Order;
use app::services::PollState;
use f017_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Washer 2 from minute 0. It looks like running for 10 minutes after it stopped.
struct Washer2<'a> {
    f: Floor<'a>,
    on: Metered,
    start: i64,
}

impl<'a> Washer2<'a> {
    async fn at_minute_0(app: &'a Application) -> Self {
        let f = floor(app).await;
        let on = f.free(&f.washer2).await;
        let start = f.now();
        Self { f, on, start }
    }

    fn at(&self, min: i64) -> i64 {
        self.start + min * MIN
    }

    /// The clock never goes back: two steps of one minute stay in order.
    fn until(&self, min: i64) {
        self.f.wait((self.at(min) - self.f.now()).max(0));
    }

    async fn runs(&self, from: i64) {
        self.on.starts(self.at(from)).await;
    }

    async fn ran(&self, from: i64, to: i64) {
        self.on.ends(self.at(from), self.at(to)).await;
    }

    async fn marked(&self, min: i64, order: &Order, step: Value) {
        self.until(min);
        self.f.marked(order, &[step]).await;
    }

    async fn put_in(&self, min: i64, step: Value) -> Order {
        self.until(min);
        let order = self.f.sell(1, 0, None).await;
        self.f.marked(&order, &[step]).await;
        order
    }

    /// Put in while the meter could not be reached, so that nobody was asked whether it ran.
    async fn put_in_unasked(&self, min: i64, washes: i64) -> Order {
        self.unasked(min, washes, self.wash()).await
    }

    async fn unasked(&self, min: i64, washes: i64, step: Value) -> Order {
        self.until(min);
        let order = self.f.sell(washes, 0, None).await;
        self.on.goes_offline(self.f.app, self.f.now()).await;
        self.f.marked(&order, &[step]).await;
        let recording = PollState::Recording;
        self.on.is(self.f.app, recording, None, self.f.now()).await;
        order
    }

    fn wash(&self) -> Value {
        put_in(wash(1), &self.f.washer2)
    }

    fn both_are_in_it(&self) -> Value {
        answered(said(self.wash(), "in_it"), "together")
    }

    /// In which minute the work on wash `no` of `order` ended, and whether Washer 2 started again.
    async fn did(&self, order: &Order, no: usize) -> (Option<i64>, bool) {
        let page = self.f.page().await;
        let orders = page.prop("orders").unwrap().as_array().unwrap();
        let row = orders.iter().find(|o| o["number"] == json!(order.number));
        let run = &row.expect("the order is in the queue")["runs"][no - 1];
        let finished = run["finished_ms"].as_i64();
        (
            finished.map(|ms| (ms - self.start).div_euclid(MIN)),
            run["again"] == true,
        )
    }
}

/// "They are already in it", with the order's other wash, that went in with no question.
#[laravel::test]
async fn f017_as1_6_a_second_wash_has_the_runs_of_the_first(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    let ana = w.put_in_unasked(0, 2).await;
    let second = said(put_in(wash(2), &w.f.washer2), "in_it");
    w.marked(1, &ana, second).await;
    let ben = w.put_in(3, w.both_are_in_it()).await;
    w.until(9);
    w.ran(-20, -1).await;
    for (order, no) in [(&ana, 1), (&ana, 2), (&ben, 1)] {
        assert_eq!(w.did(order, no).await, (None, false), "wash {no}");
    }
    w.runs(12).await;
    w.until(50);
    w.ran(12, 50).await;
    for (order, no) in [(&ana, 1), (&ana, 2), (&ben, 1)] {
        assert_eq!(w.did(order, no).await, (Some(50), false), "wash {no}");
    }
}

/// The order that went in just before was put in the wrong washer after all.
#[laravel::test]
async fn f017_as1_5_it_stays_so_when_the_order_it_joined_is_moved(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    let ana = w.put_in_unasked(0, 1).await;
    let ben = w.put_in(1, w.both_are_in_it()).await;
    w.until(9);
    w.ran(-20, -1).await;
    w.runs(12).await;
    w.until(46);
    w.ran(12, 46).await;
    assert_eq!(w.did(&ben, 1).await, (Some(46), false));

    w.marked(50, &ana, moved(wash(1), &w.f.p.washer)).await;
    assert_eq!(w.did(&ben, 1).await, (Some(46), false));
}

/// That it had stopped was said by the one that went in last, and not by the one before.
#[laravel::test]
async fn f017_as1_5_it_had_stopped_also_when_who_said_so_is_moved(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    w.put_in(0, said(w.wash(), "in_it")).await;
    let taken_out = answered(said(w.wash(), "stopped"), "taken_out");
    let ben = w.put_in(3, taken_out).await;
    let dan = w.put_in(4, w.both_are_in_it()).await;
    w.marked(5, &ben, moved(wash(1), &w.f.p.washer)).await;
    w.until(9);
    w.ran(-20, 2).await;
    w.runs(12).await;
    assert_eq!(w.did(&dan, 1).await, (None, false));
    w.until(50);
    w.ran(12, 50).await;
    assert_eq!(w.did(&dan, 1).await, (Some(50), false));
}

/// Marked in there by mistake and out again before these went in: they are with who stayed.
#[laravel::test]
async fn f017_as1_5_they_are_with_the_clothes_that_were_still_in_it(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    let ana = w.put_in_unasked(0, 1).await;
    let with_ana = answered(w.wash(), "together");
    let mistake = w.unasked(3, 1, with_ana).await;
    w.marked(4, &mistake, moved(wash(1), &w.f.p.washer)).await;
    let ben = w.put_in(5, w.both_are_in_it()).await;
    w.until(9);
    w.ran(-20, 2).await;
    for order in [&ana, &ben] {
        assert_eq!(w.did(order, 1).await, (Some(2), false), "{}", order.number);
    }
}

/// "Still in it" about the others counts as it was when these went in, and not what comes after.
#[laravel::test]
async fn f017_as1_5_a_later_still_in_it_is_only_of_its_order(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    let ana = w.put_in_unasked(0, 1).await;
    w.until(3);
    w.ran(-20, 1).await;
    w.runs(3).await;
    w.marked(4, &ana, on("still_in", wash(1))).await;
    let ben = w.put_in(6, w.both_are_in_it()).await;
    w.until(45);
    w.ran(3, 45).await;
    w.runs(50).await;
    w.until(50);
    assert_eq!(w.did(&ben, 1).await, (Some(45), true));
    w.marked(51, &ana, on("still_in", wash(1))).await;
    assert_eq!(w.did(&ana, 1).await, (None, false));
    assert_eq!(w.did(&ben, 1).await, (Some(45), true));
}

#[laravel::test]
async fn f017_as1_5_still_in_it_of_the_second_is_not_of_the_third(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    w.put_in_unasked(0, 1).await;
    let ben = w.put_in(4, w.both_are_in_it()).await;
    let cara = w.put_in(7, w.both_are_in_it()).await;
    w.until(9);
    w.ran(-20, -1).await;
    w.runs(12).await;
    w.until(45);
    w.ran(12, 45).await;
    w.runs(48).await;
    w.marked(50, &ben, on("still_in", wash(1))).await;
    assert_eq!(w.did(&ben, 1).await, (None, false));
    assert_eq!(w.did(&cara, 1).await, (Some(45), true));
}

/// Joined to who joined others, minutes after the last of them and longer after the first.
#[laravel::test]
async fn f017_as1_5_the_third_is_as_the_second(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-40).await;
    let ana = w.put_in_unasked(0, 1).await;
    w.until(4);
    w.ran(-40, 1).await;
    w.runs(4).await;
    w.marked(7, &ana, on("still_in", wash(1))).await;
    let ben = w.put_in(9, w.both_are_in_it()).await;
    let cara = w.put_in(12, w.both_are_in_it()).await;
    w.until(16);
    w.ran(4, 6).await;
    w.runs(16).await;
    for order in [&ana, &ben, &cara] {
        assert_eq!(w.did(order, 1).await, (None, false), "{}", order.number);
    }
    w.until(50);
    w.ran(16, 50).await;
    for order in [&ana, &ben, &cara] {
        let did = w.did(order, 1).await;
        assert_eq!(did, (Some(50), false), "{}", order.number);
    }
}

/// They went in long before, and a moment ago somebody said that they are still in it.
#[laravel::test]
async fn f017_as1_5_they_wait_for_the_run_that_those_still_in_it_wait_for(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    let ana = w.put_in(0, w.wash()).await;
    w.runs(1).await;
    w.until(20);
    w.ran(1, 20).await;
    w.runs(22).await;
    w.marked(28, &ana, on("still_in", wash(1))).await;
    let ben = w.put_in(30, w.both_are_in_it()).await;
    w.until(37);
    w.ran(22, 27).await;
    // Also when those have left the queue.
    assert_eq!(w.did(&ana, 1).await, (None, false));
    assert_eq!(w.did(&ben, 1).await, (None, false));
    let left = [step("packed"), step("released")];
    w.f.marked(&ana, &left).await;
    assert_eq!(w.did(&ben, 1).await, (None, false));
}

/// What was said of a run counts for all that it can be of, however long before it was.
#[laravel::test]
async fn f017_as1_5_it_is_known_what_was_said_long_before(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    let ana = w.put_in(0, put_in(wash(1), &w.f.p.washer)).await;
    w.runs(60).await;
    let xena = w.put_in(100, said(w.wash(), "stopped")).await;
    w.ran(60, 99).await;
    let out = [on("take_out", wash(1)), step("packed"), step("released")];
    w.until(101);
    w.f.marked(&xena, &out).await;
    w.marked(200, &ana, moved(wash(1), &w.f.washer2)).await;
    w.runs(202).await;
    let ben = w.put_in(205, w.both_are_in_it()).await;
    w.until(240);
    w.ran(202, 240).await;
    assert_eq!(w.did(&ben, 1).await, (Some(240), false));

    w.until(250);
    let left = [step("packed"), step("released")];
    w.f.marked(&ana, &left).await;
    assert_eq!(w.did(&ben, 1).await, (Some(240), false));
}

/// One after the other joined the last, and only the last one is left.
#[laravel::test]
async fn f017_as1_5_it_is_known_what_was_said_to_the_first_of_many(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    let mut orders = vec![w.put_in(0, said(w.wash(), "stopped")).await];
    for min in [9, 18, 27, 36, 45] {
        if min == 18 {
            w.ran(-20, 0).await;
            w.runs(17).await;
        }
        orders.push(w.put_in(min, w.both_are_in_it()).await);
    }
    w.until(55);
    w.ran(17, 55).await;
    let last = orders.pop().unwrap();
    assert_eq!(w.did(&last, 1).await, (Some(55), false));
    for order in &orders {
        let left = [step("packed"), step("released")];
        w.f.marked(order, &left).await;
    }
    assert_eq!(w.did(&last, 1).await, (Some(55), false));
}

/// "Still in it" is about the machine that it was in then.
#[laravel::test]
async fn f017_as1_9_moved_back_still_in_it_of_the_other_machine_does_not_count(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    let washer1 = &w.f.p.washer;
    let order = w.put_in(0, w.wash()).await;
    w.runs(1).await;
    w.until(40);
    w.ran(1, 40).await;
    w.marked(50, &order, moved(wash(1), washer1)).await;
    w.marked(56, &order, on("still_in", wash(1))).await;
    w.marked(60, &order, moved(wash(1), &w.f.washer2)).await;
    assert_eq!(w.did(&order, 1).await, (Some(40), false));
    w.runs(61).await;
    assert_eq!(w.did(&order, 1).await, (Some(40), true));
    // But what was said in this machine does.
    w.marked(62, &order, on("still_in", wash(1))).await;
    w.until(66);
    w.ran(61, 66).await;
    for machine in [washer1, &w.f.washer2] {
        w.marked(80, &order, moved(wash(1), machine)).await;
    }
    assert_eq!(w.did(&order, 1).await, (Some(66), false));
}

#[laravel::test]
async fn f017_as1_9_still_in_it_of_the_wrong_machine_does_not_count(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    let washer1 = put_in(wash(1), &w.f.p.washer);
    let order = w.put_in(0, washer1).await;
    w.runs(1).await;
    w.until(40);
    w.ran(1, 40).await;
    w.marked(46, &order, on("still_in", wash(1))).await;
    w.marked(50, &order, moved(wash(1), &w.f.washer2)).await;
    assert_eq!(w.did(&order, 1).await, (Some(40), false));
}

/// Moved to a machine that had stopped, away and back: the next start is still its own.
#[laravel::test]
async fn f017_as1_9_moved_away_and_back_the_next_start_is_its_own(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    let washer1 = &w.f.p.washer;
    let order = w.put_in(0, put_in(wash(1), washer1)).await;
    w.runs(20).await;
    let stopped = said(moved(wash(1), &w.f.washer2), "stopped");
    w.marked(30, &order, stopped).await;
    w.ran(20, 28).await;
    w.runs(35).await;
    w.until(65);
    w.ran(35, 65).await;
    for machine in [washer1, &w.f.washer2] {
        w.marked(70, &order, moved(wash(1), machine)).await;
    }
    assert_eq!(w.did(&order, 1).await, (Some(65), false));
}

/// The run of the first wash was over, and the washer had started again, when the second was marked.
#[laravel::test]
async fn f017_as1_4_already_in_it_is_the_run_that_was_going_then(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(1).await;
    w.until(22);
    let ana = w.f.sell(2, 0, None).await;
    w.marked(22, &ana, said(w.wash(), "in_it")).await;
    w.until(30);
    w.ran(1, 28).await;
    w.runs(30).await;
    let second = said(put_in(wash(2), &w.f.washer2), "in_it");
    w.marked(31, &ana, second).await;
    let ben = w.put_in(32, w.both_are_in_it()).await;
    for (order, no) in [(&ana, 2), (&ben, 1)] {
        assert_eq!(w.did(order, no).await, (None, false), "wash {no}");
    }
    w.until(70);
    w.ran(30, 70).await;
    for (order, no) in [(&ana, 2), (&ben, 1)] {
        assert_eq!(w.did(order, no).await, (Some(70), false), "wash {no}");
    }
}

/// So it is also when the first wash was moved there, or moved away and back, after that run.
#[laravel::test]
async fn f017_as1_4_also_when_the_first_was_moved_there_before(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    let other = put_in(wash(1), &w.f.p.washer);
    let ana = w.put_in(0, other).await;
    let ben = w.put_in(1, w.wash()).await;
    w.runs(2).await;
    w.until(30);
    w.ran(2, 28).await;
    let beside = |machine| answered(moved(wash(1), machine), "together");
    w.marked(33, &ben, beside(&w.f.p.washer)).await;
    w.marked(35, &ben, moved(wash(1), &w.f.washer2)).await;
    w.marked(36, &ana, beside(&w.f.washer2)).await;
    w.runs(37).await;
    let cara = w.put_in(40, w.both_are_in_it()).await;
    assert_eq!(w.did(&cara, 1).await, (None, false));
    w.until(75);
    w.ran(37, 75).await;
    assert_eq!(w.did(&cara, 1).await, (Some(75), false));
}

/// The one that went in just before was marked on a tablet that was offline, and came in late.
#[laravel::test]
async fn f017_as1_6_a_second_wash_stays_so_after_the_other_order_left(app: Application) {
    let w = Washer2::at_minute_0(&app).await;
    w.runs(-20).await;
    let ana = w.put_in_unasked(0, 2).await;
    let second = said(put_in(wash(2), &w.f.washer2), "in_it");
    w.marked(8, &ana, second).await;
    w.f.wait(w.at(5) - w.f.now());
    let ben = w.unasked(5, 1, answered(w.wash(), "together")).await;
    w.until(10);
    w.ran(-20, 2).await;
    w.runs(12).await;
    w.until(52);
    w.ran(12, 50).await;
    assert_eq!(w.did(&ana, 2).await, (Some(50), false));

    w.until(53);
    w.f.marked(&ben, &[step("packed"), step("released")]).await;
    assert_eq!(w.did(&ana, 2).await, (Some(50), false));
}
