//! Spec 002 US4: the open cycle and today's count on the status card, live; the readings page's
//! cycle bands and its history by shop-local day, with flags and gaps in words.

use crate::f001_recorder_common;
use crate::f002_cycles_common;

use app::support::fake::channel_of;
use std::sync::Arc;

use app::http::resources::{LiveEvent, StatusPage};
use app::models::{
    Cycle, CycleClosing, CycleFlag, CycleGap, Event, EventKind, Fitting, GapCause,
    IncompleteReason, Machine, Meter, Shop, User, Witness,
};
use app::services::cycles::Output;
use app::services::{Clock, LiveKind};
use app::support::fake::ManualClock;
use app::support::shop_time;
use f001_recorder_common::Rig;
use f002_cycles_common::{dryers, feed_each, recording, washers, with_tail};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use tokio::sync::broadcast::error::TryRecvError;

/// A `cycle` event the shop stream sent, and the fake clock's time when it was sent.
struct Sent {
    at_ms: i64,
    body: Value,
}

struct Played {
    sent: Vec<Sent>,
    /// The machine on the status page when the first `in_progress` event went out.
    status_at_open: Value,
}

/// rec-01 through a fake meter one reading a second, then standby: every `cycle` event the shop
/// stream sends.
async fn play_rec01() -> Played {
    let rig = Rig::new().await;
    let f = rig.register_meter().await;
    let rec = recording("rec-01.csv");
    let mut feed = rig.recorder.live().subscribe();
    let mut played = Played {
        sent: Vec::new(),
        status_at_open: Value::Null,
    };
    let samples = with_tail(&rec.params(), &rec.samples);
    let standby = std::iter::repeat_n(rec.standby_w(), 240);
    for power_w in samples.iter().map(|s| s.power_w).chain(standby) {
        f.meter.set(|p| p.power_w = power_w);
        rig.step().await;
        loop {
            let msg = match feed.try_recv() {
                Ok(msg) => msg,
                Err(TryRecvError::Lagged(_)) => continue,
                Err(_) => break,
            };
            if !matches!(msg.kind, LiveKind::Cycle { .. }) {
                continue;
            }
            let Some(LiveEvent::Cycle(body)) =
                LiveEvent::cycle(&f.shop, &msg, rig.now()).await.unwrap()
            else {
                panic!("a cycle message of the shop gives a cycle event");
            };
            let body = serde_json::to_value(body).unwrap();
            if played.status_at_open.is_null() && body["cycle"]["status"] == "in_progress" {
                let page = StatusPage::load(
                    &f.shop,
                    &rig.recorder.live().snapshot(),
                    &rig.drivers,
                    rig.now(),
                )
                .await
                .unwrap();
                played.status_at_open = serde_json::to_value(&page.machines[0]).unwrap();
            }
            played.sent.push(Sent {
                at_ms: rig.now(),
                body,
            });
        }
    }
    rig.stop().await;
    played
}

#[laravel::test]
async fn f002_us4_as1_cycle_in_progress_shows_within_60_s(_app: Application) {
    let played = play_rec01().await;
    let open = played
        .sent
        .iter()
        .find(|s| s.body["cycle"]["status"] == "in_progress")
        .expect("an in_progress cycle event");
    let started = open.body["cycle"]["started_ms"].as_i64().unwrap();
    assert!(
        open.at_ms - started <= 60_000,
        "sent {} ms after the start",
        open.at_ms - started
    );
    assert_eq!(open.body["cycles_today"], 1);
    let machine = &played.status_at_open;
    assert_eq!(machine["cycle"]["started_ms"], started);
    assert_eq!(machine["cycle"]["ended_ms"], Value::Null);
    assert_eq!(machine["cycles_today"], 1);
}

#[laravel::test]
async fn f002_us4_as2_complete_cycle_shows_within_3_min_of_standby(_app: Application) {
    let played = play_rec01().await;
    let done = played
        .sent
        .iter()
        .find(|s| s.body["cycle"]["status"] == "complete")
        .expect("a complete cycle event");
    let ended = done.body["cycle"]["ended_ms"].as_i64().expect("ended_ms");
    assert!(done.body["cycle"]["energy_wh"].as_f64().unwrap() > 0.0);
    assert!(
        done.at_ms - ended <= 180_000,
        "sent {} ms after the end",
        done.at_ms - ended
    );
    assert_eq!(done.body["cycles_today"], 1);
}

/// Each output decided at the reading it was fed: an open within 60 s of the cycle's first
/// reading and a close within 3 min of its last, for every bench recording (SC-004).
#[test]
fn f002_sc004_latency_within_60_s_and_3_min() {
    let mut failures = Vec::new();
    for rec in washers().into_iter().chain(dryers()) {
        let samples = with_tail(&rec.params(), &rec.samples);
        let decided = feed_each(&rec.params(), &samples);
        for (s, outputs) in samples.iter().zip(&decided) {
            for o in outputs {
                let late = match *o {
                    Output::Opened { started_ms } => (s.ts_ms - started_ms > 60_000)
                        .then(|| format!("opened {} ms late", s.ts_ms - started_ms)),
                    Output::Closed { ended_ms, .. } => (s.ts_ms - ended_ms > 180_000)
                        .then(|| format!("closed {} ms late", s.ts_ms - ended_ms)),
                    _ => None,
                };
                failures.extend(late.map(|l| format!("{}: {l}", rec.file)));
            }
        }
        let opened = decided
            .iter()
            .flatten()
            .filter(|o| matches!(o, Output::Opened { .. }));
        assert_eq!(opened.count(), rec.marks.len(), "{}", rec.file);
    }
    f002_cycles_common::assert_all(&failures);
}

struct Fixture {
    owner: User,
    shop: Shop,
    machine: Machine,
    meter: Meter,
    now: i64,
}

/// An owner and a shop at UTC+8 with "Washer 1" and its meter, at 10:00 local on 2026-12-05.
async fn fixture(app: &Application) -> Fixture {
    let zone = "Asia/Manila";
    let today = shop_time::date("2026-12-05").unwrap();
    let now = shop_time::local_midnight_ms(today, zone).unwrap() + 10 * 3_600_000;
    app.swap_as(Arc::new(ManualClock::new(now)) as Arc<dyn Clock>);
    let owner = User::factory().create().await.unwrap();
    let shop = Shop::factory()
        .state(|s, _| s.time_zone(zone.to_owned()))
        .create()
        .await
        .unwrap();
    let machine = Machine::factory()
        .recycle(&shop)
        .state(|m, _| m.name("Washer 1"))
        .create()
        .await
        .unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    create!(Fitting {
        shop_id: shop.id,
        machine_id: machine.id,
        channel_id: channel_of(meter.id, 1),
        from_ms: now - 30 * 86_400_000,
    })
    .await
    .unwrap();
    Fixture {
        owner,
        shop,
        machine,
        meter,
        now,
    }
}

impl Fixture {
    fn witness(&self) -> Witness {
        Witness {
            shop_id: self.shop.id,
            machine_id: self.machine.id,
            channel_id: channel_of(self.meter.id, 1),
            profile_id: self.machine.profile_id,
            profile_validated: true,
        }
    }

    /// A closed cycle of 40 minutes.
    async fn cycle(&self, started_ms: i64, reason: Option<IncompleteReason>) -> Cycle {
        Cycle::open(self.witness(), started_ms).await.unwrap();
        let closing = CycleClosing {
            ended_ms: started_ms + 2_400_000,
            reason,
            energy_wh: 120.0,
            peak_w: 480.0,
        };
        Cycle::close(self.machine.id, started_ms, closing)
            .await
            .unwrap();
        Cycle::find_started(self.machine.id, started_ms)
            .await
            .unwrap()
            .unwrap()
    }

    async fn gap(&self, started_ms: i64, ended_ms: i64) -> Event {
        create!(Event {
            shop_id: self.shop.id,
            meter_id: Some(self.meter.id),
            machine_id: Some(self.machine.id),
            kind: EventKind::Gap,
            cause: Some(GapCause::MeterUnreachable),
            started_ms,
            ended_ms: Some(ended_ms),
            actor_user_id: None,
        })
        .await
        .unwrap()
    }

    fn path(&self, query: &str) -> String {
        format!(
            "/shops/{}/machines/{}/readings{query}",
            self.shop.id, self.machine.id
        )
    }

    /// Local midnight `days` days before today.
    fn midnight(&self, days: i64) -> i64 {
        self.now - 10 * 3_600_000 - days * 86_400_000
    }
}

#[laravel::test]
async fn f002_us4_as3_flags_are_shown_in_words_with_cause(app: Application) {
    let f = fixture(&app).await;
    let started = f.now - 3_000_000;
    let c = f.cycle(started, Some(IncompleteReason::EndInGap)).await;
    let gap = f.gap(started + 600_000, started + 700_000).await;
    CycleGap::link(c.id, gap.id).await.unwrap();
    Cycle::open(f.witness(), f.now - 60_000).await.unwrap();
    Cycle::flag(f.machine.id, f.now - 60_000, CycleFlag::BoundaryUncertain)
        .await
        .unwrap();

    let page = app
        .get(f.path(""))
        .acting_as(&f.owner)
        .await
        .assert_inertia();
    page.component("MachineReadings")
        .equals("machine.cycle.status", "in_progress")
        .equals("machine.cycle.boundary_uncertain", true)
        .equals("machine.cycles_today", 2)
        .equals("history.days.0.items.0.cycle.status", "in_progress")
        .equals(
            "history.days.0.items.2.cycle.incomplete_reason",
            "end_in_gap",
        )
        .equals("history.days.0.items.2.cycle.gaps.0.event_id", gap.id)
        .equals(
            "history.days.0.items.2.cycle.gaps.0.cause",
            "meter_unreachable",
        )
        .equals("history.days.0.items.2.cycle.profile.key", "general-washer")
        .equals("cycles_in_window.0.id", c.id)
        .equals(
            "labels.cycles.end_in_gap",
            "End not recorded (metering gap)",
        )
        .equals(
            "labels.cycles.boundary_uncertain",
            "Boundary with the next cycle unclear",
        )
        .equals(
            "labels.causes.meter_unreachable",
            "Meter not answering on the network",
        );
}

#[laravel::test]
async fn f002_us4_as4_history_newest_first_with_daily_counts_in_shop_zone(app: Application) {
    let f = fixture(&app).await;
    // 00:30 local on the 5th is still the 4th in UTC.
    let starts = [
        f.midnight(0) + 1_800_000,
        f.midnight(0) + 5 * 3_600_000,
        f.midnight(1) + 20 * 3_600_000,
        f.midnight(2) + 8 * 3_600_000,
        f.midnight(2) + 12 * 3_600_000,
        f.midnight(2) + 16 * 3_600_000,
        f.midnight(9) + 8 * 3_600_000,
    ];
    for s in starts {
        f.cycle(s, None).await;
    }

    let page = app
        .get(f.path(""))
        .acting_as(&f.owner)
        .await
        .assert_inertia();
    let history = page.prop("history").unwrap().clone();
    let days: Vec<(String, i64)> = history["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["date"].as_str().unwrap().to_owned(),
                d["count"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        days,
        [
            ("2026-12-05".to_owned(), 2),
            ("2026-12-04".to_owned(), 1),
            ("2026-12-03".to_owned(), 3),
        ]
    );
    let first_day: Vec<i64> = history["days"][0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["cycle"]["started_ms"].as_i64().unwrap())
        .collect();
    assert_eq!(first_day, [starts[1], starts[0]]);
    assert_eq!(history["before"], "2026-11-29");
    page.equals("machine.cycles_today", 2);

    let older = app
        .get(f.path("?before=2026-11-29"))
        .acting_as(&f.owner)
        .await
        .assert_inertia();
    older
        .equals("history.days.0.date", "2026-11-26")
        .equals("history.days.0.count", 1)
        .equals("history.before", Value::Null);

    let r = app
        .get(f.path("?before=last-week"))
        .acting_as(&f.owner)
        .await;
    r.assert_status(400);
    r.assert_inertia()
        .component("MachineReadings")
        .satisfies("fields.before", |m: String| m.contains("YYYY-MM-DD"));
}

#[laravel::test]
async fn f002_us3_as3_long_gap_shows_in_history_as_uncounted_stretch(app: Application) {
    let f = fixture(&app).await;
    let first = f.midnight(0) + 3_600_000;
    f.cycle(first, None).await;
    let gap = f.gap(first + 2_500_000, first + 4_000_000).await;
    f.cycle(first + 4_200_000, None).await;

    let page = app
        .get(f.path(""))
        .acting_as(&f.owner)
        .await
        .assert_inertia();
    page.equals("history.days.0.count", 2)
        .equals("history.days.0.items.0.type", "cycle")
        .equals("history.days.0.items.1.type", "gap")
        .equals("history.days.0.items.1.event_id", gap.id)
        .equals("history.days.0.items.1.cause", "meter_unreachable")
        .equals("history.days.0.items.1.ended_ms", first + 4_000_000)
        .equals("history.days.0.items.2.type", "cycle")
        .has_count("history.days.0.items", 3);
}
