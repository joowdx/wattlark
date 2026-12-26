//! Two weeks of a shop, the same in each run: from Monday 2 November 2026, 09:00, and read
//! on the 16th at 10:50, when two machines run and a meter has just stopped answering. Washer 2's meter was replaced on the 9th, and Dryer 2's is off since the 12th.

use app::actions::catalogue_items::{self, ItemChanges};
use app::models::{
    Account, AuditAction, AuditEntity, AuditEntry, Cycle, CycleClosing, CycleGap, Event, EventKind,
    Fitting, GapCause, IncompleteReason, Machine, MachineKind, Meter, MeterChannel, NewAuditEntry,
    Order, ReadingMinute, Shift, Shop, Witness,
};
use app::services::cycles::journal;
use app::support::Money;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use super::f014_common::f003::ledger::run as sql;
use super::f014_common::f003::shifts::at;
use super::f014_common::f003::{phone, sell, voids};
use super::f014_common::money::by_reference;
use super::f014_common::{Floor, MIN, SEC, dry, floor, on, put_in, wash};

const DAY: i64 = 24 * 60 * MIN;
const DAYS: i64 = 14;
const REPLACED: i64 = 7;
const TURNED_OFF: i64 = 10;
/// A run is read each five seconds for so long.
const RUN: i64 = 40 * MIN;
const STEP: i64 = 5 * SEC;

const CAUSES: [GapCause; 7] = [
    GapCause::ServerStopped,
    GapCause::ServerOffline,
    GapCause::RouterUnreachable,
    GapCause::MeterUnreachable,
    GapCause::MeterError,
    GapCause::AuthFailed,
    GapCause::MeterRestarted,
];

pub struct Past<'a> {
    pub floor: Floor<'a>,
    /// Midnight of the first day in the shop's zone.
    first: i64,
    account: Option<Account>,
    /// Who measured each machine from when; Washer 2 is there twice.
    fitted: Vec<(Machine, Meter, i64)>,
    shift: Option<Shift>,
    order: Option<Order>,
}

pub async fn two_weeks(app: &Application) -> Past<'_> {
    app.travel_to("2026-11-02T01:00:00Z".parse::<Timestamp>().unwrap());
    let floor = floor(app).await;
    for (shop, name) in [(&floor.p.shop, "The Shop"), (&floor.p.other_shop, "Zebra")] {
        update!(Shop::query().filter(Shop::id.eq(shop.id)) { name: name })
            .await
            .unwrap();
    }
    let first = at(&floor.p, "2026-11-02T00:00");
    let mut past = Past {
        floor,
        first,
        account: None,
        fitted: Vec::new(),
        shift: None,
        order: None,
    };
    past.meters().await;
    for day in 0..DAYS {
        past.meters_change(day).await;
        past.machines(day).await;
        past.losses(day).await;
        past.counter(day).await;
    }
    past.other_events().await;
    past.go(past.end());
    past.machines(DAYS).await;
    let (kind, cause) = (EventKind::Gap, Some(GapCause::MeterError));
    let on = past.on(DAYS);
    past.lost(on.first(), kind, cause, past.end() - 30 * SEC, None, "")
        .await;
    past
}

impl Past<'_> {
    /// Both clocks, the one of the shop and the one of the framework, are at `ms`.
    fn go(&self, ms: i64) {
        self.floor.wait(ms - self.floor.now());
        let time = Timestamp::from_millisecond(ms).unwrap();
        self.floor.app.travel_to(time);
    }

    fn hour(&self, day: i64, hour: i64) -> i64 {
        self.first + day * DAY + hour * 60 * MIN
    }

    /// When the shop is read.
    fn end(&self) -> i64 {
        self.hour(DAYS, 10) + 50 * MIN
    }

    async fn changed(&self, entity: AuditEntity, id: Uuid, action: AuditAction, data: Value) {
        AuditEntry::append(NewAuditEntry {
            actor: Some(self.floor.p.owner.id),
            shop: Some(self.floor.p.shop.id),
            entity,
            entity_id: id,
            action,
            data,
        })
        .await
        .unwrap();
    }

    /// The four meters, the one that replaced another, and the one that was turned off.
    async fn meters(&mut self) {
        let shop = &self.floor.p.shop;
        let account = create!(Account {
            shop_id: shop.id,
            vendor: "tplink".to_owned(),
            username: "meters@example.test".to_owned(),
            password_ct: vec![0u8; 32],
            password_nonce: vec![0u8; 24],
            password_set_ms: self.floor.now(),
        })
        .await
        .unwrap();
        let machines = [
            self.floor.p.washer.clone(),
            self.floor.washer2.clone(),
            self.floor.p.dryer.clone(),
            self.floor.dryer2.clone(),
        ];
        for (n, machine) in (1..).zip(machines) {
            let meter = self.meter(&account, n).await;
            self.fit(&machine, meter, None).await;
        }
        self.account = Some(account);
    }

    /// What the owner changed on the meters on `day`.
    async fn meters_change(&mut self, day: i64) {
        self.go(self.hour(day, 8));
        if day == REPLACED {
            let (washer, old, _) = self.fitted[1].clone();
            update!(Fitting::query().filter(Fitting::channel_id.eq(old.id)) {
                to_ms: Some(self.floor.now())
            })
            .await
            .unwrap();
            let meter = self.meter(self.account.as_ref().unwrap(), 5).await;
            self.fit(&washer, meter, Some(old.id)).await;
        }
        if day == TURNED_OFF {
            let off = self.fitted[3].1.id;
            update!(Meter::query().filter(Meter::id.eq(off)) { enabled: false })
                .await
                .unwrap();
            let data = json!({ "enabled": false });
            self.changed(AuditEntity::Meter, off, AuditAction::Disable, data)
                .await;
        }
    }

    async fn meter(&self, account: &Account, n: i64) -> Meter {
        let meter = create!(Meter {
            shop_id: account.shop_id,
            account_id: account.id,
            mac: format!("A8:42:A1:00:00:{n:02X}"),
            driver: "simulated".to_owned(),
            model: "P110M".to_owned(),
            last_ip: Some(format!("192.168.1.{}", 20 + n)),
            created_ms: self.floor.now(),
        })
        .await
        .unwrap();
        // As the rebuild makes it: the plug's id, and number 1.
        create!(MeterChannel {
            id: meter.id,
            shop_id: meter.shop_id,
            meter_id: meter.id,
            number: 1,
        })
        .await
        .unwrap();
        let data = json!({
            "mac": meter.mac, "driver": meter.driver, "account_id": account.id,
            "ip": meter.last_ip, "model": meter.model,
        });
        self.changed(AuditEntity::Meter, meter.id, AuditAction::Create, data)
            .await;
        meter
    }

    async fn fit(&mut self, machine: &Machine, meter: Meter, replaced: Option<Uuid>) {
        let from_ms = self.floor.now();
        let fitted = create!(Fitting {
            shop_id: machine.shop_id,
            machine_id: machine.id,
            channel_id: meter.id,
            from_ms,
        })
        .await
        .unwrap();
        let mut data = json!({ "machine_id": machine.id, "channel_id": meter.id });
        if let Some(old) = replaced {
            data["replaced_channel_id"] = json!(old);
        }
        self.changed(
            AuditEntity::Assignment,
            fitted.id,
            AuditAction::Create,
            data,
        )
        .await;
        self.fitted.push((machine.clone(), meter, from_ms));
    }

    /// The meters that measure on `day`, each with its machine.
    fn on(&self, day: i64) -> Vec<(Machine, Meter)> {
        let old = if day < REPLACED { 4 } else { 1 };
        let off = if day < TURNED_OFF { usize::MAX } else { 3 };
        let all = self.fitted.iter().enumerate();
        all.filter(|(i, _)| *i != old && *i != off)
            .map(|(_, (machine, meter, _))| (machine.clone(), meter.clone()))
            .collect()
    }

    /// One run of each machine, a quarter of an hour apart from 10:00.
    async fn machines(&self, day: i64) {
        for (i, (machine, meter)) in (0..).zip(self.on(day)) {
            let from = self.hour(day, 10) + i * 15 * MIN;
            self.reads(&machine, &meter, from, i + day).await;
            if machine.kind == MachineKind::Dryer {
                let to = from + RUN + 15 * MIN;
                journal::replay_machine(&machine, from, to).await.unwrap();
            } else {
                self.washes(&machine, &meter, from, day).await;
            }
        }
    }

    /// The readings of a run and ten quiet minutes after it, and their minutes.
    async fn reads(&self, machine: &Machine, meter: &Meter, from: i64, seed: i64) {
        let past = self.end() - from;
        let (reads, on) = ((RUN + 10 * MIN).min(past) / STEP, RUN / STEP);
        let power = format!("CASE WHEN n < {on} THEN 280 + (n * 7 + {seed}) % 23 ELSE 1.5 END");
        let (shop, machine, meter) = (machine.shop_id, machine.id, meter.id);
        sql(&format!(
            "WITH RECURSIVE s(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM s WHERE n < {reads})
             INSERT INTO readings (channel_id, ts_ms, shop_id, machine_id, power_w, voltage_v,
                                   current_a, relay_on)
             SELECT '{meter}', {from} + n * {STEP}, '{shop}', '{machine}', {power}, 229.5,
                    ({power}) / 229.5, 1 FROM s"
        ))
        .await
        .unwrap();
        for minute in 0..(RUN.min(past) / MIN) {
            let minute = ReadingMinute {
                channel_id: meter,
                minute_ms: from + minute * MIN,
                shop_id: shop,
                machine_id: Some(machine),
                samples: 12,
                power_avg_w: 291.0,
                power_min_w: 280.0,
                power_max_w: 302.0,
                voltage_avg_v: Some(229.5),
                current_avg_a: Some(1.268),
                energy_wh: 4.85,
                relay_off_any: Some(false),
            };
            minute.store().await.unwrap();
        }
    }

    /// A washer's cycle: each third one is incomplete.
    async fn washes(&self, machine: &Machine, meter: &Meter, started_ms: i64, day: i64) {
        let witness = Witness {
            shop_id: machine.shop_id,
            machine_id: machine.id,
            channel_id: meter.id,
            profile_id: machine.profile_id,
            profile_validated: true,
        };
        Cycle::open(witness, started_ms).await.unwrap();
        if started_ms + RUN > self.end() {
            return;
        }
        let reason = match day {
            3 => Some(IncompleteReason::StoppedMidway),
            6 => Some(IncompleteReason::MeterChanged),
            9 => Some(IncompleteReason::StartInGap),
            12 => Some(IncompleteReason::EndInGap),
            _ => None,
        };
        let closing = CycleClosing {
            ended_ms: started_ms + RUN,
            reason,
            energy_wh: 194.0 + day as f64,
            peak_w: 302.0,
        };
        Cycle::close(machine.id, started_ms, closing).await.unwrap();
    }

    async fn event(&self, of: Option<&(Machine, Meter)>, kind: EventKind, start: i64) -> Event {
        self.lost(of, kind, None, start, Some(start), "").await
    }

    async fn lost(
        &self,
        of: Option<&(Machine, Meter)>,
        kind: EventKind,
        cause: Option<GapCause>,
        started_ms: i64,
        ended_ms: Option<i64>,
        detail: &str,
    ) -> Event {
        create!(Event {
            shop_id: self.floor.p.shop.id,
            meter_id: of.map(|(_, meter)| meter.id),
            machine_id: of.map(|(machine, _)| machine.id),
            kind,
            cause,
            started_ms,
            ended_ms,
            detail: detail.to_owned(),
        })
        .await
        .unwrap()
    }

    /// A loss a day, of each cause twice: what the server lost, all meters lost.
    async fn losses(&self, day: i64) {
        let cause = CAUSES[day as usize % CAUSES.len()];
        let on = self.on(day);
        let start = self.hour(day, 14);
        let of = if cause.is_shop_wide() {
            &on[..]
        } else {
            &on[..1]
        };
        for (i, one) in (0..).zip(of) {
            let start = start + i;
            let ended = Some(start + (3 + day) * MIN);
            let kind = EventKind::Gap;
            let gap = self
                .lost(Some(one), kind, Some(cause), start, ended, "")
                .await;
            let cycle = Cycle::last_ended_of_machine(one.0.id).await.unwrap();
            if let Some(cycle) = cycle.filter(|_| day % 3 == 0) {
                CycleGap::link(cycle.id, gap.id).await.unwrap();
            }
        }
    }

    /// One event of each other kind on the last days.
    async fn other_events(&self) {
        let on = self.on(DAYS - 1);
        let time = |n: i64| self.hour(12, 16) + n * MIN;
        let first = Some(&on[0]);
        for (n, kind) in [
            (0, EventKind::RelayOff),
            (1, EventKind::MeterRestarted),
            (2, EventKind::WrongMeter),
            (3, EventKind::MeterDisabled),
            (4, EventKind::MeterEnabled),
        ] {
            self.event(first, kind, time(n)).await;
        }
        let moved = "192.168.1.21 to 192.168.1.31";
        let kind = EventKind::AddressChanged;
        self.lost(first, kind, None, time(5), Some(time(5)), moved)
            .await;
        for (n, kind) in [(6, EventKind::ClockAdjusted), (7, EventKind::StorageLow)] {
            self.event(None, kind, time(n)).await;
        }
    }

    /// A day at the counter: a shift of ana with cash, GCash and a void, the owner's own orders in
    /// the Queue, and a price that changed.
    async fn counter(&mut self, day: i64) {
        let f = &self.floor;
        let p = &f.p;
        let order = f.sell(1, 1, Some("Mrs. Cruz")).await;
        self.go(self.hour(day, 9));
        let shift = f.opens(&p.ana).await;
        let washes = [
            p.line(&p.wash, 1 + day % 2).await,
            p.line(&p.detergent, 2).await,
        ];
        sell(f.app, &p.ana, p, &shift, None, &washes).await;
        f.wait(MIN);
        let dries = [p.line(&p.dry, 1).await];
        let reference = format!("10020030{day:02}");
        sell(f.app, &p.ana, p, &shift, Some(&reference), &dries).await;
        f.wait(MIN);
        let wrong = sell(f.app, &p.ana, p, &shift, None, &dries).await;
        f.wait(MIN);
        let asked = phone::request_void(&p.ana, &wrong, "wrong item").await;
        let asked = asked.unwrap();
        self.go(self.hour(day, 10));
        if day % 4 != 3 {
            let outcome = if day % 4 == 2 { "reject" } else { "approve" };
            let answer = voids::decide(f.app, p, &asked, outcome, "seen").await;
            answer.assert_redirect_to(p.voids());
        }
        self.go(self.hour(day, 11));
        f.marked(&order, &[put_in(wash(1), &p.washer)]).await;
        f.wait(40 * MIN);
        // The last order is still in the washer, and each third one waits to be dried.
        if day < DAYS - 1 {
            f.marked(&order, &[on("take_out", wash(1))]).await;
        }
        if day < DAYS - 1 && day % 3 != 0 {
            f.marked(&order, &[put_in(dry(1), &p.dryer)]).await;
            f.wait(40 * MIN);
            f.marked(&order, &[on("take_out", dry(1))]).await;
        }
        self.go(self.hour(day, 13));
        let later = f.sell_later(Some(&shift), 1, 0).await;
        if day % 2 == 0 {
            f.takes_cash(&p.ana, &shift, &later).await;
        } else if day % 5 == 0 {
            let gcash = by_reference(p.gcash.id, "7766554433");
            f.takes(&p.ana, &shift, &later, gcash).await.unwrap();
        }
        self.go(self.hour(day, 17));
        let shift = if day == DAYS - 1 {
            shift
        } else {
            f.closes(&p.ana, &shift, 50_000 + day * 1_000).await
        };
        if day == 5 {
            let dearer = ItemChanges {
                price: Some(Money(5_500)),
                ..Default::default()
            };
            let now = f.now();
            let done = catalogue_items::update(p.owner.id, &p.detergent, dearer, now).await;
            done.unwrap();
        }
        self.shift = Some(shift);
        self.order = Some(order);
    }

    /// The owner's pages, each by its name and its address.
    pub fn pages(&self) -> Vec<(String, String)> {
        let p = &self.floor.p;
        let (shift, order) = (
            self.shift.as_ref().unwrap().id,
            self.order.as_ref().unwrap().id,
        );
        let mut pages: Vec<(String, String)> = [
            "counter",
            "settings",
            "queue",
            "released",
            "unpaid",
            "status",
            "events",
            "machines",
            "attendants",
            "devices",
            "prices",
            "payments",
            "voids",
            "held",
            "shifts",
            "items",
            "stock",
            "reconciliations",
            "meters",
        ]
        .iter()
        .map(|page| ((*page).to_owned(), p.path(&format!("/{page}"))))
        .collect();
        let days = "from=2026-11-02&to=2026-11-15";
        let machines = [
            ("washer", &p.washer),
            ("washer2", &self.floor.washer2),
            ("dryer", &p.dryer),
            ("dryer2", &self.floor.dryer2),
        ];
        for (name, machine) in machines {
            let id = machine.id;
            let window = "from=2026-11-04T10:00&to=2026-11-04T10:20";
            for (page, path) in [
                (
                    "readings",
                    p.path(&format!("/machines/{id}/readings?{window}")),
                ),
                (
                    "reconciliation",
                    format!("/machines/{id}/reconciliation?{days}"),
                ),
                ("events", p.path(&format!("/events?machine_id={id}"))),
            ] {
                pages.push((format!("{page} of {name}"), path));
            }
        }
        for (name, path) in [
            ("items of two weeks", p.path(&format!("/items?{days}"))),
            ("all shifts", p.path(&format!("/shifts?{days}"))),
            (
                "all reconciliations",
                p.path(&format!("/reconciliations?{days}")),
            ),
            ("no shift", p.path("/counter/2026-11-10")),
            (
                "gcash",
                p.path(&format!(
                    "/payments-taken?{days}&method={}",
                    p.gcash.method_id
                )),
            ),
            ("shift", format!("/shifts/{shift}")),
            (
                "reconciliation of a shift",
                format!("/shifts/{shift}/reconciliation"),
            ),
            ("order", format!("/orders/{order}")),
        ] {
            pages.push((name.to_owned(), path));
        }
        pages
    }

    /// What the API says of the same, each by its name and its address.
    pub fn answers(&self) -> Vec<(String, String)> {
        let shop = self.floor.p.shop.id;
        let answer = |name: &str, path: String| (format!("api {name}"), path);
        let mut answers = vec![
            answer("shops", "/api/shops".to_owned()),
            answer("machines", format!("/api/shops/{shop}/machines")),
            answer("accounts", format!("/api/shops/{shop}/accounts")),
            answer("devices", format!("/api/shops/{shop}/meters")),
            answer("status", format!("/api/shops/{shop}/status")),
            answer("events", format!("/api/events?shop_id={shop}&limit=500")),
            answer("audit", "/api/audit?limit=500".to_owned()),
        ];
        for (n, (_, meter, _)) in (1..).zip(&self.fitted) {
            let from = self.hour(if n == 5 { 8 } else { 2 }, 10) + 45 * MIN;
            let to = from + 2 * MIN;
            let id = meter.id;
            let path = format!("/api/readings?channel_id={id}&from_ms={from}&to_ms={to}");
            answers.push(answer(&format!("readings {n}"), path));
        }
        answers
    }
}
