//! 022 US3: a machine measured by a Shelly. The simulated ones answer on loopback only, and the
//! server believes that they are at private addresses of the shop.

mod f001_recorder_common;
#[path = "f022_common/page.rs"]
mod page;
#[path = "f022_common/shelly.rs"]
mod shelly;
mod shelly_meter;

use std::sync::Arc;

use app::models::{
    ApplianceProfile, Cycle, CycleStatus, Event, EventKind, GapCause, Machine, Meter, MeterChannel,
    PasswordStatus, Reading,
};
use app::services::Diagnosis;
use app::support::fake::channel_of;
use app::support::shop_time;
use f001_recorder_common::*;
use laravel::model::update;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use page::*;
use serde_json::{Value, json};
use shelly::{Had, ShellyLan};
use shelly_meter::{FakeShelly, Line};

const SHELLY_IP: &str = "10.0.22.30";
const OTHER_IP: &str = "10.0.22.77";
/// As the file `plus_1pm` tells it.
const SHELLY_MAC: &str = "AA:BB:CC:00:01:01";
const MODEL: &str = "SNSW-001P16EU";
const PASSWORD: &str = "own-shelly-password-3";
const HOUR: i64 = 3_600_000;

/// The shop's pages, and a network with Shellys beside the simulated meters.
struct Laundry<'a> {
    p: Page<'a>,
    lan: ShellyLan,
}

/// A Shelly Plus 1PM that measures a machine.
struct Fitted {
    meter: Arc<FakeShelly>,
    id: Uuid,
    machine: Uuid,
}

impl Fitted {
    async fn stored(&self) -> Meter {
        Meter::find(self.id).await.unwrap().unwrap()
    }

    fn power(&self, watts: f64) {
        self.meter.set_powers(&json!(watts));
    }
}

impl<'a> Laundry<'a> {
    async fn new(app: &'a Application) -> Self {
        let mut p = Page::new(app).await;
        let lan = ShellyLan::join(&mut p.t).await;
        p.t.serve(app);
        app.swap(p.t.drivers.clone());
        Self { p, lan }
    }

    /// A Shelly that is read already.
    async fn fitted(&self, password: Option<&str>) -> Fitted {
        let fitted = self.fit(password).await;
        self.p.t.run_secs(2).await;
        fitted
    }

    async fn fit(&self, password: Option<&str>) -> Fitted {
        let profile = ApplianceProfile::shipped_id("general-dryer", 1);
        let machine = self.p.t.machine_with(&self.p.shop, profile).await;
        let meter = self.lan.put(SHELLY_IP, "plus_1pm", password).await;
        let had = Had {
            driver: "shelly",
            model: MODEL,
            mac: SHELLY_MAC,
            ip: SHELLY_IP,
            account: None,
            password,
        };
        let id = had.on(&self.p.t, self.p.shop.id, machine).await;
        let fitted = Fitted { meter, id, machine };
        fitted.power(2.0);
        fitted
    }

    async fn post(&self, path: &str, body: Value) -> TestResponse {
        self.p
            .app
            .post(format!("/api/shops/{}/{path}", self.p.shop.id))
            .acting_as(&self.p.t.owner)
            .json(body)
            .await
    }

    async fn found(&self, body: Value) -> Vec<Value> {
        let r = self.post("scan", body).await;
        r.assert_ok();
        r.json().as_array().expect("a list").clone()
    }

    async fn prop(&self, path: &str, name: &str) -> Value {
        let page = self.p.get(path).await.assert_inertia();
        page.prop(name).unwrap_or(&Value::Null).clone()
    }

    /// The row of `machine` in the list `name` of a page of the shop.
    async fn row_of(&self, page: &str, name: &str, machine: Uuid) -> Value {
        let rows = self.prop(&self.p.path(page), name).await;
        let is_it = |row: &&Value| [&row["id"], &row["machine_id"]].contains(&&json!(machine));
        let row = rows.as_array().unwrap().iter().find(is_it);
        row.unwrap_or_else(|| panic!("not on {page}: {rows}"))
            .clone()
    }
}

/// `row` without the names and ids that differ between two machines.
fn alike(mut row: Value, drop: &[&str]) -> Value {
    fn clean(value: &mut Value, drop: &[&str]) {
        match value {
            Value::Object(fields) => {
                fields.retain(|key, _| !drop.contains(&key.as_str()));
                fields.values_mut().for_each(|v| clean(v, drop));
            }
            Value::Array(all) => all.iter_mut().for_each(|v| clean(v, drop)),
            _ => {}
        }
    }
    clean(&mut row, drop);
    row
}

#[laravel::test]
async fn f022_as3_1_a_shelly_is_found_by_the_scan_and_added(app: Application) {
    let l = Laundry::new(&app).await;
    let meter = l.lan.put(SHELLY_IP, "plus_1pm", Some(PASSWORD)).await;
    let machine = l.p.t.machine(&l.p.shop).await;
    let found = l.found(json!({})).await;
    assert_eq!(found.len(), 1, "{found:?}");
    for (field, value) in [
        ("mac", json!(SHELLY_MAC)),
        ("ip", json!(SHELLY_IP)),
        ("maker", json!("Shelly")),
        ("model", json!("Plus 1PM")),
        ("kind", json!("wired")),
        ("name", json!("Washer 1")),
        ("app", json!("the Shelly app")),
        ("support", json!("supported")),
        ("sign_in", json!("password")),
        ("channels", json!(1)),
        ("registered", Value::Null),
    ] {
        assert_eq!(found[0][field], value, "{field}");
    }
    assert_eq!(meter.log().status, 0, "a scan signs in to nothing");

    let body = json!({
        "mac": SHELLY_MAC, "ip": SHELLY_IP, "password": PASSWORD, "machine_id": machine,
    });
    let r = l.post("meters", body).await;
    r.assert_status(201);
    let id: Uuid = serde_json::from_value(r.json()["id"].clone()).unwrap();
    let stored = Meter::find(id).await.unwrap().unwrap();
    assert_eq!((&*stored.driver, &*stored.model), ("shelly", MODEL));
    assert_eq!(stored.name.as_deref(), Some("Washer 1"));
    assert_eq!(stored.account_id, None);
    let from = l.p.t.now() + 1;
    l.p.t.run_secs(3).await;
    // Stopping writes the last seconds down.
    l.p.t.stop().await;
    let channel = MeterChannel::query().filter(MeterChannel::meter_id.eq(id));
    let channel = channel.first().await.unwrap().unwrap();
    let read = Reading::between(channel.id, from, i64::MAX).await;
    let read = read.unwrap();
    assert_eq!(read.len(), 3);
    assert!(
        read.iter()
            .all(|r| r.power_w == 951.2 && r.machine_id == Some(machine))
    );
}

#[laravel::test]
async fn f022_as3_1_a_shelly_that_the_scan_does_not_reach_is_added_by_address(app: Application) {
    let l = Laundry::new(&app).await;
    l.lan.put(SHELLY_IP, "plus_1pm", Some(PASSWORD)).await;
    l.lan.beyond_the_scan(SHELLY_IP);
    assert_eq!(l.found(json!({})).await, Vec::<Value>::new());
    let found = l.found(json!({ "ip": SHELLY_IP })).await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["mac"], SHELLY_MAC);

    let body = json!({ "mac": SHELLY_MAC, "ip": SHELLY_IP, "password": PASSWORD });
    l.post("meters", body).await.assert_status(201);
    let stored = Meter::query().first().await.unwrap().expect("one meter");
    assert_eq!(stored.last_ip.as_deref(), Some(SHELLY_IP));
    l.p.t.stop().await;
}

/// Beside a Tapo that gives the same powers.
#[laravel::test]
async fn f022_as3_2_a_load_is_counted_and_shown_as_for_a_tapo(app: Application) {
    let l = Laundry::new(&app).await;
    let t = &l.p.t;
    let s = l.fit(Some(PASSWORD)).await;
    let account = l.p.account(TAPO_USERNAME).await;
    let tapo = l.p.with_account(&account, 1).await;
    let profile = ApplianceProfile::shipped_id("general-dryer", 1);
    let twin = tapo.machines[0];
    let machine = Machine::query().filter(Machine::id.eq(twin));
    update!(machine {
        profile_id: profile
    })
    .await
    .unwrap();
    t.recorder.reload(tapo.device).await.unwrap();
    // Both have their first reading now.
    t.settle().await;
    let start = t.now();
    let play = async |watts: f64, secs: u32| {
        s.power(watts);
        tapo.meter.set(|m| m.power_w = watts);
        t.run_secs(secs).await;
    };

    play(2.0, 5).await;
    play(400.0, 600).await;
    let shown = l.row_of("status", "machines", s.machine).await;
    assert_eq!(shown["status"]["code"], "running", "{shown}");
    for (page, list) in [("status", "machines"), ("queue", "machines")] {
        let of = async |machine| l.row_of(page, list, machine).await["status"].clone();
        assert_eq!(of(s.machine).await, of(twin).await, "{page}");
    }
    play(2.0, 1200).await;

    let all = async |machine| {
        Cycle::of_machine_between(machine, 0, i64::MAX)
            .await
            .unwrap()
    };
    let (ours, theirs) = (all(s.machine).await, all(twin).await);
    assert_eq!(ours.len(), 1, "{ours:?}");
    let told = |c: &Cycle| (c.started_ms, c.ended_ms, c.status, c.energy_wh, c.peak_w);
    assert_eq!(told(&ours[0]), told(&theirs[0]));
    assert_eq!(ours[0].status, CycleStatus::Complete);
    assert_eq!(ours[0].channel_id, channel_of(s.id, 1));

    for page in ["status", "queue"] {
        let of = async |machine| l.row_of(page, "machines", machine).await["status"].clone();
        assert_eq!(of(s.machine).await, of(twin).await, "{page}");
    }
    let own = [
        "id",
        "machine_id",
        "machine_name",
        "name",
        "meter",
        "channel_id",
        "href",
        "url",
    ];
    let readings = async |machine| {
        let path = l.p.path(&format!("machines/{machine}/readings?last=3600"));
        let page = l.p.get(&path).await.assert_inertia();
        page.component("MachineReadings");
        ["series", "totals", "cycles_in_window", "history"]
            .map(|name| alike(page.prop(name).expect(name).clone(), &own))
    };
    assert_eq!(readings(s.machine).await, readings(twin).await);

    // The load may begin before midnight.
    let day = |ms| shop_time::local_text(ms, &l.p.shop.time_zone).unwrap()[..10].to_owned();
    let days = format!("?from={}&to={}", day(start), day(t.now()));
    let rows = l
        .prop(&l.p.path(&format!("reconciliations{days}")), "rows")
        .await;
    let of = |machine: Uuid| {
        let row = rows.as_array().unwrap().iter();
        let mut row = row.filter(|r| r["machine"]["id"] == json!(machine));
        alike(row.next().expect("a row").clone(), &own)
    };
    assert_eq!(of(s.machine), of(twin));
    let entries = async |machine| {
        let path = format!("/machines/{machine}/reconciliation{days}");
        alike(l.prop(&path, "entries").await, &own)
    };
    let ours = entries(s.machine).await;
    assert_ne!(ours, json!([]), "the cycle that nobody sold");
    assert_eq!(ours, entries(twin).await);
    t.stop().await;
}

/// The one event of `kind` that is open, or else the last.
async fn last(meter: Uuid, kind: EventKind) -> Event {
    let all = events_for(meter).await;
    let of = of_kind(&all, kind).pop();
    of.unwrap_or_else(|| panic!("no {kind:?}: {all:?}")).clone()
}

#[laravel::test]
async fn f022_as3_3_unplugged_or_without_a_network_is_lost_with_its_cause(app: Application) {
    let l = Laundry::new(&app).await;
    let s = l.fitted(Some(PASSWORD)).await;
    #[rustfmt::skip]
    let causes = [
        (Diagnosis::MeterUnreachable("no answer".into()), GapCause::MeterUnreachable, "offline"),
        // What is wrong on the server's side is no fault of the meter.
        (Diagnosis::RouterUnreachable("no router".into()), GapCause::RouterUnreachable, "no_reading"),
        (Diagnosis::ServerOffline("no network".into()), GapCause::ServerOffline, "no_reading"),
    ];
    for (n, (diagnosis, cause, code)) in (1..).zip(causes) {
        l.p.t.diag.set_default(diagnosis);
        let before = l.p.t.now();
        s.meter.set(|m| m.line = Line::Gone);
        l.p.t.run_secs(15).await;
        let status = l.row_of("status", "machines", s.machine).await["status"].clone();
        assert_eq!(status["code"], code, "{cause:?}");
        assert_eq!(status["cause"], json!(cause));

        s.meter.set(|m| m.line = Line::Good);
        l.p.t.run_secs(3).await;
        let events = events_for(s.id).await;
        assert_eq!(gaps(&events).len(), n, "{events:?}");
        let lost = last(s.id, EventKind::Gap).await;
        assert_eq!((lost.cause, lost.started_ms), (Some(cause), before));
        assert!(lost.ended_ms.is_some(), "{cause:?}");
    }
    l.p.t.stop().await;
}

#[laravel::test]
async fn f022_as3_3_a_switch_turned_off_is_told_and_not_a_loss(app: Application) {
    let l = Laundry::new(&app).await;
    let s = l.fitted(Some(PASSWORD)).await;
    s.meter.switch(false);
    s.power(0.0);
    l.p.t.run_secs(5).await;
    let status = l.row_of("status", "machines", s.machine).await["status"].clone();
    assert_eq!(status["code"], "switched_off");
    assert_eq!(last(s.id, EventKind::RelayOff).await.ended_ms, None);

    s.meter.switch(true);
    l.p.t.run_secs(3).await;
    assert!(last(s.id, EventKind::RelayOff).await.ended_ms.is_some());
    assert!(gaps(&events_for(s.id).await).is_empty());
    l.p.t.stop().await;
}

#[laravel::test]
async fn f022_as3_4_a_shelly_with_another_address_is_found_again(app: Application) {
    let l = Laundry::new(&app).await;
    let s = l.fitted(Some(PASSWORD)).await;
    l.lan.moved(SHELLY_IP, OTHER_IP);
    l.p.t.run_secs(25).await;
    assert_eq!(s.stored().await.last_ip.as_deref(), Some(SHELLY_IP));
    l.p.t.run_secs(15).await;

    assert_eq!(s.stored().await.last_ip.as_deref(), Some(OTHER_IP));
    last(s.id, EventKind::AddressChanged).await;
    assert!(last(s.id, EventKind::Gap).await.ended_ms.is_some());
    let from = l.p.t.now();
    l.p.t.run_secs(3).await;
    assert_eq!(readings_since(s.id, from).await, 3);
    l.p.t.stop().await;
}

/// Its numbers are never those of the machine, and it is not waited for.
#[laravel::test]
async fn f022_as3_4_another_shelly_at_the_old_address_is_not_read_for_it(app: Application) {
    another_at_the_old_address(&app, PASSWORD).await;
}

/// Its refusal is not that of the machine's meter.
#[laravel::test]
async fn f022_as3_4_another_shelly_with_another_password_is_not_waited_for(app: Application) {
    another_at_the_old_address(&app, "the-one-of-the-other").await;
}

async fn another_at_the_old_address(app: &Application, password: &str) {
    let l = Laundry::new(app).await;
    let s = l.fitted(Some(PASSWORD)).await;
    l.lan.moved(SHELLY_IP, OTHER_IP);
    let other = l.lan.put(SHELLY_IP, "plus_1pm", Some(password)).await;
    other.set_mac("AA:BB:CC:00:01:99");
    let from = l.p.t.now() + 1;
    l.p.t.run_secs(10).await;

    assert_eq!(s.stored().await.last_ip.as_deref(), Some(OTHER_IP));
    last(s.id, EventKind::WrongMeter).await;
    assert_eq!(s.stored().await.password_status, PasswordStatus::Ok);
    let read = Reading::between(channel_of(s.id, 1), from, i64::MAX).await;
    let read = read.unwrap();
    assert!(!read.is_empty(), "read again at its new address");
    assert!(read.iter().all(|r| r.power_w == 2.0), "{read:?}");
    l.p.t.stop().await;
}

/// Not one request but the two that read. A reading a minute stands for the day.
#[laravel::test]
async fn f022_as3_5_a_day_of_reading_never_switches_or_sets_anything(app: Application) {
    let l = Laundry::new(&app).await;
    let t = &l.p.t;
    let s = l.fitted(Some(PASSWORD)).await;
    for _ in 0..24 * 60 {
        t.clock.advance(60_000);
        t.settle().await;
    }
    assert!(s.meter.log().status >= 24 * 60);

    s.meter.set_password(Some("changed-in-the-app"));
    t.run_secs(20).await;
    assert_eq!(
        s.stored().await.password_status,
        PasswordStatus::NeedsPassword
    );
    s.meter.set_password(Some(PASSWORD));
    t.clock.advance(HOUR);
    t.run_secs(3).await;
    assert_eq!(s.stored().await.password_status, PasswordStatus::Ok);

    s.meter.switch(false);
    t.run_secs(3).await;
    s.meter.switch(true);
    l.lan.moved(SHELLY_IP, OTHER_IP);
    t.run_secs(120).await;
    assert_eq!(s.stored().await.last_ip.as_deref(), Some(OTHER_IP));

    let log = s.meter.log();
    assert_eq!(log.unlisted, 0);
    let signed: Vec<_> = log.signed.keys().collect();
    assert_eq!(signed, ["/rpc/Shelly.GetStatus"], "no sign-in but to read");
    t.stop().await;
}

#[laravel::test]
async fn f022_as3_5_adding_and_a_new_password_never_switch_or_set_anything(app: Application) {
    let l = Laundry::new(&app).await;
    let meter = l.lan.put(SHELLY_IP, "plus_1pm", Some(PASSWORD)).await;
    l.found(json!({})).await;
    l.found(json!({ "ip": SHELLY_IP })).await;
    let body = |password: &str| json!({ "mac": SHELLY_MAC, "ip": SHELLY_IP, "password": password });
    let wrong = l.post("meters", body("wrong")).await;
    assert_eq!(wrong.json()["error"], "password_refused");
    let added = l.post("meters", body(PASSWORD)).await;
    added.assert_status(201);
    let id = added.json()["id"].as_str().unwrap().to_owned();
    l.p.t.run_secs(3).await;

    meter.set_password(Some("changed-in-the-app"));
    let to = format!("/meters/{id}/password");
    l.p.api_save(&to, "wrong").await.assert_status(422);
    l.p.api_save(&to, "changed-in-the-app").await.assert_ok();
    l.p.t.run_secs(3).await;
    for action in ["disable", "enable"] {
        let path = format!("/meters/{id}/{action}");
        let owner = &l.p.t.owner;
        let done = app.post(path).acting_as(owner).from(&l.p.path("meters"));
        done.await.assert_redirect_to(l.p.path("meters"));
        l.p.t.run_secs(3).await;
    }
    assert_eq!(meter.log().unlisted, 0);
    l.p.t.stop().await;
}

/// The meter tells another address of its own, and that its maker's cloud is not connected.
#[laravel::test]
async fn f022_as3_6_only_the_shops_own_network_is_asked(app: Application) {
    let l = Laundry::new(&app).await;
    let s = l.fitted(Some(PASSWORD)).await;
    s.meter.set(|m| {
        m.status["cloud"]["connected"] = false.into();
        m.status["wifi"]["sta_ip"] = "8.8.4.4".into();
        m.about["name"] = "shelly.example.com".into();
    });
    l.p.t.run_secs(30).await;
    assert_eq!(readings_since(s.id, l.p.t.now() - 30_000).await, 30);
    l.lan.moved(SHELLY_IP, OTHER_IP);
    l.p.t.run_secs(40).await;
    assert_eq!(s.stored().await.last_ip.as_deref(), Some(OTHER_IP));
    assert_eq!(l.lan.asked(), [SHELLY_IP, OTHER_IP]);
    l.p.t.stop().await;
}

#[laravel::test]
async fn f022_as3_6_no_name_and_no_public_address_is_asked(app: Application) {
    let l = Laundry::new(&app).await;
    for typed in [
        "shellyplus1pm-aabbcc000101.local",
        "shelly.example.com",
        "8.8.8.8",
        "10.0.22.30/rpc/Switch.Toggle",
    ] {
        let r = l.post("scan", json!({ "ip": typed })).await;
        r.assert_status(422);
        assert!(r.json()["fields"]["ip"].is_string(), "{typed}");
        let body = json!({ "mac": SHELLY_MAC, "ip": typed, "password": PASSWORD });
        let r = l.post("meters", body).await;
        assert!(r.status().is_client_error(), "{typed}: {}", r.text());
    }
    assert_eq!(l.lan.asked(), Vec::<String>::new());
    l.p.t.stop().await;
}

#[laravel::test]
async fn f022_as3_7_an_unsupported_model_is_listed_and_not_added(app: Application) {
    let l = Laundry::new(&app).await;
    let meter = l.lan.put(SHELLY_IP, "plus_1", None).await;
    let (mut code, mut mac) = (Value::Null, Value::Null);
    meter.set(|m| (code, mac) = (m.about["model"].clone(), m.about["mac"].clone()));
    let mac = mac.as_str().unwrap().as_bytes().chunks(2);
    let mac: Vec<_> = mac.map(|two| str::from_utf8(two).unwrap()).collect();
    let mac = mac.join(":");

    let found = l.found(json!({})).await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["mac"], json!(mac));
    assert_eq!(found[0]["support"], "not_yet");
    assert_eq!(
        (&found[0]["maker"], &found[0]["model"]),
        (&json!("Shelly"), &code)
    );
    assert_eq!(l.found(json!({ "ip": SHELLY_IP })).await, found);

    let r = l
        .post("meters", json!({ "mac": mac, "ip": SHELLY_IP }))
        .await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "unsupported_model", "{}", r.text());
    assert_eq!(count("meters").await, 0);
    l.p.t.stop().await;
}

/// A Shelly locks itself after ten wrong ones (001 FR-024).
#[laravel::test]
async fn f022_as3_3_a_refused_password_is_tried_once_an_hour(app: Application) {
    let l = Laundry::new(&app).await;
    let t = &l.p.t;
    let s = l.fitted(Some(PASSWORD)).await;
    s.meter.set_password(Some("changed-in-the-app"));
    t.run_secs(20).await;
    let lost = last(s.id, EventKind::Gap).await;
    assert_eq!(lost.cause, Some(GapCause::AuthFailed));
    assert_eq!(
        s.stored().await.password_status,
        PasswordStatus::NeedsPassword
    );

    for hour in 1..=2 {
        let refused = s.meter.log().refused;
        // The first try was up to 20 s ago.
        for _ in 0..59 {
            t.clock.advance(60_000);
            t.settle().await;
        }
        assert_eq!(s.meter.log().refused, refused, "hour {hour}: left alone");
        t.clock.advance(60_000);
        t.settle().await;
        let after = s.meter.log().refused;
        assert!((1..=2).contains(&(after - refused)), "hour {hour}: once");
    }
    s.meter.set_password(Some(PASSWORD));
    t.clock.advance(HOUR);
    t.run_secs(2).await;
    assert_eq!(s.stored().await.password_status, PasswordStatus::Ok);
    t.stop().await;
}

#[laravel::test]
async fn f022_as3_1_the_page_tells_where_the_password_is_and_how_long_a_lock_is(app: Application) {
    let l = Laundry::new(&app).await;
    let s = l.fitted(Some(PASSWORD)).await;
    let row = l.p.row(s.id).await;
    for (field, value) in [
        ("maker", json!("Shelly")),
        ("model", json!("Plus 1PM")),
        ("app", json!("the Shelly app")),
        ("sign_in", json!("password")),
        ("has_switch", json!(true)),
        ("open", json!(false)),
        ("password_needed", json!(false)),
    ] {
        assert_eq!(row[field], value, "{field}");
    }

    let to = of_meter(s.id);
    let refused = l.p.after(&l.p.save(&to, "wrong").await).await;
    refused
        .assert_inertia()
        .equals("errors._code", "password_refused");
    for _ in 0..12 {
        l.p.api_save(&to, "wrong").await.assert_status(422);
    }
    let locked = l.p.after(&l.p.save(&to, "wrong").await).await;
    locked
        .assert_inertia()
        .equals("errors._code", "locked")
        .equals(
            "errors.password",
            "Too many wrong passwords. The meter is locked for a while. Try again in 5 minutes.",
        );
    l.p.t.stop().await;
}

/// The page warns that anyone on the network can switch it: it is open and has a switch.
#[laravel::test]
async fn f022_as3_1_a_shelly_without_a_password_is_read_and_warned_of(app: Application) {
    let l = Laundry::new(&app).await;
    let s = l.fitted(None).await;
    assert!(readings_since(s.id, 0).await > 0);
    let row = l.p.row(s.id).await;
    assert_eq!(
        (&row["open"], &row["has_switch"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(row["password_needed"], false);
    assert_eq!(row["password_set_ms"], Value::Null);

    // A password for it is kept, but nothing says whether it is right.
    let to = of_meter(s.id);
    let saved = l.p.save(&to, PASSWORD).await;
    saved.assert_redirect_to(l.p.path("meters"));
    let page = l.p.after(&saved).await;
    page.assert_inertia().flash(
        "success",
        "Password saved. This meter has no password set, so it could not be tried.",
    );
    let saved = l.p.api_save(&to, "not-the-one").await;
    saved.assert_ok().assert_json_path("tried", false);

    // It gets its first password in the maker's app.
    s.meter.set_password(Some(PASSWORD));
    l.p.t.run_secs(20).await;
    let row = l.p.row(s.id).await;
    assert_eq!(
        (&row["open"], &row["password_needed"]),
        (&json!(false), &json!(true))
    );
    l.p.t.stop().await;
}
