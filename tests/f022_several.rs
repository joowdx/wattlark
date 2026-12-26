//! 022 US4: each channel of a meter has a machine or none, and the owner says which. What stops the
//! whole meter is told once with all its machines, what stops one channel of that one alone.

mod f001_recorder_common;
#[path = "f022_common/page.rs"]
mod page;

use app::http::resources::{CycleHistory, HistoryItem};
use app::models::{
    ApplianceProfile, AuditEntry, Cycle, CycleStatus, EventKind, Fitting, GapCause,
    IncompleteReason, Machine, Reading, Shop,
};
use app::services::DriverError;
use app::support::fake::{Behaviour, FAKE_OWN_PASSWORD, FAKE_THREE_CHANNELS, MeterState};
use f001_recorder_common::*;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use page::*;
use serde_json::{Value, json};

/// A channel, and the machine that it gets.
type Choice = (Uuid, Option<Uuid>);

impl Page<'_> {
    /// Meter `n` with three channels, and a dryer on each of the first `fitted`.
    async fn clamp(&self, n: u8, fitted: usize) -> Several {
        let mut machines = Vec::new();
        for _ in 0..fitted {
            machines.push(self.dryer().await);
        }
        let state = MeterState::of(FAKE_THREE_CHANNELS, &mac(n), OWN_PASSWORD);
        let shop = self.shop.clone();
        let clamp = self.t.install(shop, state, &ip(n), machines).await;
        self.t.run_secs(2).await;
        clamp
    }

    /// A machine that is running as soon as it takes power.
    async fn dryer(&self) -> Uuid {
        let profile = ApplianceProfile::shipped_id("general-dryer", 1);
        self.t.machine_with(&self.shop, profile).await
    }

    /// Saves the channels as the page does.
    async fn save_channels(&self, meter: Uuid, choices: &[Choice], sure: bool) -> TestResponse {
        self.app
            .put(format!("/meters/{meter}/channels"))
            .acting_as(&self.t.owner)
            .from(&self.path("meters"))
            .json(chosen(choices, sure))
            .header("accept", "text/html")
            .await
    }

    /// The same through the API.
    async fn api_channels(&self, meter: Uuid, choices: &[Choice], sure: bool) -> TestResponse {
        self.app
            .put(format!("/api/meters/{meter}/channels"))
            .acting_as(&self.t.owner)
            .json(chosen(choices, sure))
            .await
    }

    async fn api_fit(&self, machine: Uuid, channel: Uuid, sure: bool) -> TestResponse {
        self.app
            .put(format!("/api/machines/{machine}/channel"))
            .acting_as(&self.t.owner)
            .json(json!({ "channel_id": channel, "move": sure }))
            .await
    }

    /// The prop `name` of a page of the shop.
    async fn prop(&self, page: &str, name: &str) -> Vec<Value> {
        let page = self.get(&self.path(page)).await.assert_inertia();
        page.prop(name).unwrap().as_array().unwrap().clone()
    }

    /// The machine on Status.
    async fn on_status(&self, machine: Uuid) -> Value {
        let machines = self.prop("status", "machines").await;
        let row = machines.into_iter().find(|m| m["id"] == json!(machine));
        row.expect("every machine is on Status")
    }

    /// The events of one kind on the Events page.
    async fn listed(&self, kind: &str) -> Vec<Value> {
        let mut events = self.prop("events", "events").await;
        events.retain(|e| e["kind"] == kind);
        events
    }
}

fn chosen(choices: &[Choice], sure: bool) -> Value {
    let one = |(id, machine): &Choice| json!({ "id": id, "machine_id": machine });
    let channels: Vec<_> = choices.iter().map(one).collect();
    json!({ "channels": channels, "move": sure })
}

/// The machine of each channel.
async fn on(meter: &Several) -> Vec<Option<Uuid>> {
    let mut machines = Vec::new();
    for number in 1..=3 {
        let open = Fitting::open_for_channel(meter.channel(number)).await;
        machines.push(open.unwrap().map(|f| f.machine_id));
    }
    machines
}

/// Every fitting there ever was, and the length of the change history.
async fn written() -> (Vec<(Uuid, Option<i64>)>, i64) {
    let all = Fitting::query().order_by(Fitting::id).get().await.unwrap();
    let fittings = all.into_iter().map(|f| (f.id, f.to_ms)).collect();
    (fittings, count("audit_log").await)
}

async fn name(machine: Uuid) -> String {
    Machine::find(machine).await.unwrap().unwrap().name
}

/// Their names as one event tells them.
async fn names(machines: &[Uuid]) -> String {
    let mut all = Vec::new();
    for machine in machines {
        all.push(name(*machine).await);
    }
    all.join(", ")
}

/// Time and machine of a channel's readings in `[from, to)`.
async fn readings(channel: Uuid, from: i64, to: i64) -> Vec<(i64, Option<Uuid>)> {
    let all = Reading::between(channel, from, to).await.unwrap();
    all.iter().map(|r| (r.ts_ms, r.machine_id)).collect()
}

/// What a refusal of the API says on `field`.
#[track_caller]
fn refused_on(r: &TestResponse, is: (u16, &str), field: &str) -> String {
    r.assert_status(is.0);
    let body = r.json();
    assert_eq!(body["error"], is.1, "{body}");
    let says = body["fields"][field].as_str();
    says.unwrap_or_else(|| panic!("nothing on {field}: {body}"))
        .to_owned()
}

fn unreachable() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

#[laravel::test]
async fn f022_as4_1_each_channel_has_its_power_and_a_machine_or_none(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 0).await;
    let powers = [412.0, 3.0, 0.0];
    s.meter.set(|m| {
        for (channel, power_w) in m.channels.iter_mut().zip(powers) {
            channel.power_w = power_w;
        }
    });
    p.t.run_secs(2).await;
    let row = p.row(s.device).await;
    for (at, power_w) in powers.into_iter().enumerate() {
        let channel = &row["channels"][at];
        assert_eq!(channel["number"], json!(at + 1));
        assert_eq!(channel["machine_id"], Value::Null);
        assert_eq!(channel["last_reading"]["power_w"], json!(power_w));
    }

    let (one, two) = (p.dryer().await, p.dryer().await);
    let all = [
        (s.channel(1), Some(one)),
        (s.channel(2), None),
        (s.channel(3), Some(two)),
    ];
    let saved = p.save_channels(s.device, &all, false).await;
    saved.assert_redirect_to(p.path("meters"));
    p.after(&saved).await.assert_inertia().has_flash("success");
    assert_eq!(on(&s).await, [Some(one), None, Some(two)]);
    let row = p.row(s.device).await;
    assert_eq!(row["channels"][0]["machine_id"], json!(one));
    assert_eq!(row["channels"][1]["machine_id"], Value::Null);
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_1_the_api_answers_the_meter_and_leaves_the_channels_not_named(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 2).await;
    let third = p.dryer().await;
    let r = p
        .api_channels(s.device, &[(s.channel(3), Some(third))], false)
        .await;
    r.assert_ok();
    let meter = r.json();
    assert_eq!(
        (&meter["id"], &meter["mac"]),
        (&json!(s.device), &json!(mac(1)))
    );
    let machines = [s.machines[0], s.machines[1], third];
    for (at, machine) in machines.into_iter().enumerate() {
        let channel = &meter["channels"][at];
        assert_eq!(channel["id"], json!(s.channel(at as i64 + 1)));
        assert_eq!(channel["number"], json!(at + 1));
        assert_eq!(channel["machine_id"], json!(machine));
        assert_eq!(channel["reversed"], false);
    }

    let r = p
        .api_channels(s.device, &[(s.channel(1), None)], false)
        .await;
    r.assert_ok();
    assert_eq!(on(&s).await, [None, Some(s.machines[1]), Some(third)]);
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_the_history_stays_with_the_machine_and_the_channel_is_free(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 1).await;
    let (machine, other) = (s.machines[0], p.dryer().await);
    s.meter.set(|m| m.channels[0].power_w = 400.0);
    p.t.run_secs(60).await;
    let cycle = Cycle::open_of_machine(machine).await.unwrap();
    let cycle = cycle.expect("it runs");
    let changed = p.t.now() + 1;
    let before = readings(s.channel(1), 0, changed).await;

    // Its own channel is given up in the same save, so there is no question.
    let choices = [(s.channel(1), None), (s.channel(3), Some(machine))];
    let saved = p.save_channels(s.device, &choices, false).await;
    saved.assert_redirect_back_without_errors();
    p.t.run_secs(3).await;

    let ended = Cycle::find(cycle.id).await.unwrap().unwrap();
    assert_eq!(ended.status, CycleStatus::Incomplete);
    assert_eq!(
        ended.incomplete_reason,
        Some(IncompleteReason::MeterChanged)
    );
    assert_eq!(
        (ended.machine_id, ended.channel_id),
        (machine, s.channel(1))
    );
    assert_eq!(readings(s.channel(1), 0, changed).await, before);
    let of = |all: Vec<(i64, Option<Uuid>)>| all.into_iter().map(|(_, m)| m).collect::<Vec<_>>();
    let left = readings(s.channel(1), changed, i64::MAX).await;
    assert_eq!(of(left), [None; 3]);
    let got = readings(s.channel(3), changed, i64::MAX).await;
    assert_eq!(of(got), [Some(machine); 3]);

    let r = p
        .api_channels(s.device, &[(s.channel(1), Some(other))], false)
        .await;
    r.assert_ok();
    let taken = p.t.now() + 1;
    p.t.run_secs(2).await;
    let now = readings(s.channel(1), taken, i64::MAX).await;
    assert_eq!(of(now), [Some(other); 2]);
    assert_eq!(readings(s.channel(1), 0, changed).await, before);
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_two_machines_change_places_in_one_save(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 2).await;
    let (one, two) = (s.machines[0], s.machines[1]);
    p.t.step().await;
    let swapped = [(s.channel(1), Some(two)), (s.channel(2), Some(one))];
    let saved = p.save_channels(s.device, &swapped, false).await;
    saved.assert_redirect_back_without_errors();
    assert_eq!(on(&s).await, [Some(two), Some(one), None]);

    let all = Fitting::query().get().await.unwrap();
    assert_eq!(all.len(), 4);
    let ended: Vec<_> = all.iter().filter_map(|f| f.to_ms).collect();
    assert_eq!(ended, [p.t.now(); 2]);
    let from = p.t.now() + 1;
    p.t.run_secs(2).await;
    for (number, machine) in [(1, two), (2, one)] {
        let of = readings(s.channel(number), from, i64::MAX).await;
        assert_eq!(of.len(), 2);
        assert!(of.iter().all(|(_, m)| *m == Some(machine)), "{number}");
    }
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_a_machine_with_a_channel_moves_only_when_confirmed(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 1).await;
    let single = p.without_account(FAKE_OWN_PASSWORD, 2, OWN_PASSWORD).await;
    let field = "channels.0.machine_id";

    for (machine, holder, channel) in [
        (s.machines[0], "Simulated Clamp 3", true),
        (single.machines[0], "Simulated Wired 1", false),
    ] {
        let wanted = [(s.channel(3), Some(machine))];
        let before = written().await;
        let r = p.api_channels(s.device, &wanted, false).await;
        let says = refused_on(&r, (409, "machine_taken"), field);
        assert!(says.contains(holder), "names the meter: {says}");
        assert_eq!(says.contains("Channel 1"), channel, "{says}");
        let sent = p.save_channels(s.device, &wanted, false).await;
        sent.assert_redirect_back_with_errors(&[field]);
        let page = p.after(&sent).await.assert_inertia();
        let errors = page.prop("errors").unwrap();
        assert_eq!(errors["_code"], "machine_taken");
        assert_eq!(errors[field], json!(says));
        assert_eq!(written().await, before);

        let moved = p.save_channels(s.device, &wanted, true).await;
        moved.assert_redirect_back_without_errors();
        assert_eq!(on(&s).await, [None, None, Some(machine)]);
    }
    let left = Fitting::open_for_meter(single.device).await.unwrap();
    assert!(left.is_empty(), "the other meter is free");
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_a_channel_with_a_machine_is_taken_only_when_confirmed(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 2).await;
    let other = p.dryer().await;
    let before = written().await;
    let r = p.api_fit(other, s.channel(2), false).await;
    let says = refused_on(&r, (409, "channel_taken"), "channel_id");
    let holder = name(s.machines[1]).await;
    assert!(says.contains(&holder), "names the machine: {says}");
    assert_eq!(written().await, before);

    p.api_fit(other, s.channel(2), true).await.assert_ok();
    assert_eq!(on(&s).await, [Some(s.machines[0]), Some(other), None]);
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_all_channels_are_saved_or_none(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 1).await;
    let single = p.without_account(FAKE_OWN_PASSWORD, 2, OWN_PASSWORD).await;
    let (free, last) = (p.dryer().await, p.dryer().await);
    let other = Shop::factory().create().await.unwrap();
    let theirs = p.t.machine(&other).await;
    let state = MeterState::of(FAKE_THREE_CHANNELS, &mac(3), OWN_PASSWORD);
    let far = p.t.install(other, state, &ip(3), vec![]).await;
    let retired = Machine::factory()
        .recycle(&p.shop)
        .state(|m, _| m.active(false))
        .create();
    let retired = retired.await.unwrap().id;

    let before = written().await;
    for (what, wrong, status) in [
        (
            "a machine of another shop",
            (s.channel(3), Some(theirs)),
            422,
        ),
        ("a machine not in use", (s.channel(3), Some(retired)), 422),
        ("no machine at all", (s.channel(3), Some(Uuid::nil())), 422),
        (
            "a channel of another meter",
            (single.channel(1), Some(last)),
            422,
        ),
        (
            "a channel of another shop",
            (far.channel(1), Some(last)),
            422,
        ),
        (
            "a machine that has one",
            (s.channel(3), Some(single.machines[0])),
            409,
        ),
    ] {
        let choices = [(s.channel(2), Some(free)), wrong];
        let r = p.api_channels(s.device, &choices, false).await;
        r.assert_status(status);
        let on_it = &r.json()["fields"]["channels.1.machine_id"];
        assert!(on_it.is_string(), "{what}: {}", r.text());
        assert_eq!(written().await, before, "{what}");
        assert_eq!(on(&s).await, [Some(s.machines[0]), None, None], "{what}");
    }
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_a_channel_of_another_shop_is_fitted_to_no_machine(app: Application) {
    let p = Page::new(&app).await;
    let machine = p.dryer().await;
    let other = Shop::factory().create().await.unwrap();
    let state = MeterState::of(FAKE_THREE_CHANNELS, &mac(3), OWN_PASSWORD);
    let far = p.t.install(other, state, &ip(3), vec![]).await;
    let r = p.api_fit(machine, far.channel(2), true).await;
    assert!(r.json()["fields"]["channel_id"].is_string(), "{}", r.text());
    assert_eq!(on(&far).await, [None; 3]);
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_3_the_change_history_has_each_machine_and_its_channel(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 1).await;
    let single = p.without_account(FAKE_OWN_PASSWORD, 2, OWN_PASSWORD).await;
    let (old, new) = (s.machines[0], p.dryer().await);
    p.api_channels(s.device, &[(s.channel(1), Some(new))], false)
        .await
        .assert_ok();
    p.api_channels(single.device, &[(single.channel(1), None)], false)
        .await
        .assert_ok();

    let mut all = AuditEntry::page(u64::MAX, None).await.unwrap();
    all.retain(|e| e.entity == "assignment");
    all.reverse();
    let told: Vec<(&str, Value)> = all
        .iter()
        .map(|e| (e.action.as_str(), serde_json::from_str(&e.data).unwrap()))
        .collect();
    let at = |number: i64, machine: Uuid| json!({ "machine_id": machine, "channel_id": s.channel(number), "channel": number });
    let alone = json!({ "machine_id": single.machines[0], "channel_id": single.channel(1) });
    assert_eq!(
        told,
        [
            ("unassign", at(1, old)),
            ("assign", at(1, new)),
            ("unassign", alone)
        ]
    );
    assert!(all.iter().all(|e| e.actor_user_id == Some(p.t.owner.id)));
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_4_a_meter_that_does_not_answer_is_one_row_that_names_all(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 3).await;
    s.meter.set(|m| m.behaviour = unreachable());
    p.t.run_secs(15).await;

    let first = p.on_status(s.machines[0]).await;
    assert_eq!(first["status"]["code"], "offline");
    for (at, machine) in s.machines.iter().enumerate() {
        let row = p.on_status(*machine).await;
        let (meter, number) = (&row["meter"], at as i64 + 1);
        assert_eq!(meter["id"], json!(s.device));
        assert_eq!(meter["channel_id"], json!(s.channel(number)));
        assert_eq!(
            (&meter["channel"], &meter["channels"]),
            (&json!(number), &json!(3))
        );
        assert_eq!(
            (&meter["maker"], &meter["model"]),
            (&json!("Simulated"), &json!("Clamp 3"))
        );
        assert_eq!(
            (&meter["kind"], &meter["state"]),
            (&json!("clamp"), &json!("gap"))
        );
        assert_eq!(row["status"], first["status"], "one thing that is wrong");
    }

    let lost = p.listed("gap").await;
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert_eq!(lost[0]["place"], json!(names(&s.machines).await));
    assert_eq!(lost[0]["machine_id"], Value::Null);

    // Each of its machines has it among its own events and in its history, another machine has not.
    let other = p.dryer().await;
    for (machine, has) in [(s.machines[0], 1), (s.machines[2], 1), (other, 0)] {
        let shop = p.shop.id;
        let path = format!("/api/events?shop_id={shop}&machine_id={machine}&kind=gap");
        let events = p.app.get(path).acting_as(&p.t.owner).await;
        assert_eq!(events.json().as_array().unwrap().len(), has);
        let history = CycleHistory::load(&p.shop, machine, None, p.t.now()).await;
        let days = history.unwrap().days;
        let items = days.iter().flat_map(|day| &day.items);
        let gaps = items.filter(|item| matches!(item, HistoryItem::Gap { .. }));
        assert_eq!(gaps.count(), has, "the history of {machine}");
    }
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_4_one_silent_channel_is_offline_alone(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 3).await;
    s.meter
        .set(|m| m.channels[1].silent = Some("no power".into()));
    p.t.run_secs(15).await;

    for (at, machine) in s.machines.iter().enumerate() {
        let row = p.on_status(*machine).await;
        let (code, state) = if at == 1 {
            ("offline", "gap")
        } else {
            ("idle", "recording")
        };
        assert_eq!(row["status"]["code"], code, "channel {}", at + 1);
        assert_eq!(row["meter"]["state"], state, "channel {}", at + 1);
    }
    let row = p.on_status(s.machines[1]).await;
    assert_eq!(row["status"]["cause"], "meter_error");
    let lost = p.listed("gap").await;
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert_eq!(lost[0]["place"], json!(name(s.machines[1]).await));
    let stored = shop_events(p.shop.id, EventKind::Gap).await;
    assert_eq!(stored[0].channel_id, Some(s.channel(2)));
    assert_eq!(stored[0].cause, Some(GapCause::MeterError));
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_6_the_free_channels_have_their_meter_and_power(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 1).await;
    s.meter.set(|m| m.channels[2].power_w = 412.0);
    p.t.run_secs(2).await;
    let machine = p.dryer().await;

    let offered = p.prop("machines", "meters").await;
    let of = |number: i64| {
        offered
            .iter()
            .find(|c| c["channel_id"] == json!(s.channel(number)))
    };
    assert_eq!(offered.len(), 3, "{offered:?}");
    let third = json!({
        "channel_id": s.channel(3), "channel": 3, "channels": 3, "mac": mac(1),
        "maker": "Simulated", "model": "Clamp 3", "power_w": 412.0, "enabled": true,
        "machine_id": null,
    });
    assert_eq!(of(3), Some(&third));
    assert_eq!(of(1).unwrap()["machine_id"], json!(s.machines[0]));

    let free = p.prop("status", "unassigned").await;
    let ids: Vec<_> = free.iter().map(|m| m["channel_id"].clone()).collect();
    assert_eq!(ids, [json!(s.channel(2)), json!(s.channel(3))]);
    let third = &free[1];
    assert_eq!(third["id"], json!(s.device));
    assert_eq!(
        (&third["channel"], &third["channels"]),
        (&json!(3), &json!(3))
    );
    assert_eq!(
        (&third["maker"], &third["model"]),
        (&json!("Simulated"), &json!("Clamp 3"))
    );
    assert_eq!(third["last_reading"]["power_w"], json!(412.0));
    assert_eq!(third["state"], "recording");

    p.api_fit(machine, s.channel(3), false).await.assert_ok();
    assert_eq!(on(&s).await, [Some(s.machines[0]), None, Some(machine)]);
    assert_eq!(p.prop("status", "unassigned").await.len(), 1);
    p.t.stop().await;
}

#[laravel::test]
async fn f022_as4_7_disabling_a_meter_concerns_all_its_machines(app: Application) {
    let p = Page::new(&app).await;
    let s = p.clamp(1, 2).await;
    s.meter.set(|m| {
        m.channels[0].power_w = 400.0;
        m.channels[1].power_w = 250.0;
    });
    p.t.run_secs(60).await;
    // What the page names before the owner says yes.
    let row = p.row(s.device).await;
    let channels = row["channels"].as_array().unwrap().iter();
    let machines: Vec<_> = channels.map(|c| c["machine_id"].clone()).collect();
    let [one, two] = [s.machines[0], s.machines[1]];
    assert_eq!(machines, [json!(one), json!(two), Value::Null]);

    let sent = p
        .app
        .post(format!("/meters/{}/disable", s.device))
        .acting_as(&p.t.owner)
        .from(&p.path("meters"))
        .await;
    sent.assert_redirect_to(p.path("meters"));
    let calls = s.meter.calls();
    p.t.run_secs(5).await;
    assert_eq!(s.meter.calls(), calls, "it is read no more");
    for machine in [one, two] {
        assert_eq!(p.on_status(machine).await["status"]["code"], "disabled");
        let open = Cycle::open_of_machine(machine).await.unwrap();
        assert!(open.is_none(), "its cycle has ended");
    }
    let told = p.listed("meter_disabled").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0]["place"], json!(names(&[one, two]).await));
    assert_eq!(
        on(&s).await,
        [Some(one), Some(two), None],
        "they stay on it"
    );
    p.t.stop().await;
}
