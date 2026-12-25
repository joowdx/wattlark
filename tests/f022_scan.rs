//! 022 User Story 2: looking for meters, on the shop's network or at one address, asks every maker
//! at once and needs no sign-in (contracts/http.md "POST /shops/{shop}/scan", research R7, R8).

#[path = "f022_common/adding.rs"]
mod adding;
mod common;
mod shelly_meter;

use std::time::{Duration, Instant};

use adding::{Adding, NOWHERE, OTHER_MAKER, history_of};
use app::models::{Event, EventKind, Machine, Meter, Shop};
use app::services::meter_finder::{Identified, MeterFinder};
use app::support::fake::{
    FAKE_FOUR_CHANNELS, FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD, FAKE_TWO_CHANNELS, MeterState,
};
use app::support::shelly::ShellyFinder;
use common::meter_shop::{IP, MAC, MAC2};
use common::{PASSWORD, data};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use shelly_meter::FakeShelly;

const MAC3: &str = "AA:BB:CC:DD:EE:03";
const IP2: &str = "192.168.1.51";
const IP3: &str = "192.168.1.52";
const NOT_OF_THE_SHOP: &str = "Type an IP address of the shop's network, as 192.168.1.20.";

#[laravel::test]
async fn f022_as2_2_a_scan_lists_the_meters_of_all_makers_without_a_password(app: Application) {
    let t = Adding::new(&app).await;
    let plug = t.put_plug(IP, MAC);
    let wired = t.put(FAKE_OWN_PASSWORD, IP2, MAC2, "own-password");
    wired.set(|m| m.name = Some("Dryer 2 meter".into()));
    let theirs = t.other_maker();
    let clamp = theirs.add(IP3, MeterState::of(FAKE_FOUR_CHANNELS, MAC3, ""));

    let all = [
        json!({
            "mac": MAC, "ip": IP,
            "driver": "simulated", "maker": "Simulated", "model": "P110M", "kind": "plug",
            "name": null, "app": "the Simulated app",
            "support": "supported", "tried": true,
            "sign_in": "account", "channels": 1,
            "registered": null,
        }),
        json!({
            "mac": MAC2, "ip": IP2,
            "driver": "simulated", "maker": "Simulated", "model": "Wired 1", "kind": "wired",
            "name": "Dryer 2 meter", "app": "the Simulated app",
            "support": "supported", "tried": true,
            "sign_in": "password", "channels": 1,
            "registered": null,
        }),
        json!({
            "mac": MAC3, "ip": IP3,
            "driver": OTHER_MAKER, "maker": "Other", "model": "Clamp 4", "kind": "clamp",
            "name": null, "app": "the Other app",
            "support": "supported", "tried": false,
            "sign_in": "none", "channels": 4,
            "registered": null,
        }),
    ];
    assert_eq!(t.found().await, all);
    for meter in [plug, wired, clamp] {
        assert_eq!((meter.calls(), meter.unlisted()), (0, 0), "only looked at");
    }
}

#[laravel::test]
async fn f022_as2_2_a_meter_found_twice_is_listed_once(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    t.put_plug(IP2, MAC);
    let found = t.found().await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["mac"], MAC);
}

#[laravel::test]
async fn f022_as2_2_a_model_told_only_after_signing_in_is_unknown(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC).set(|m| m.hides_model = true);
    let wired = t.put(FAKE_OWN_PASSWORD, IP2, MAC2, "own-password");
    wired.set(|m| m.hides_model = true);

    for (found, sign_in) in t.found().await.iter().zip(["account", "password"]) {
        assert_eq!(found["maker"], "Simulated");
        assert_eq!(found["support"], "unknown");
        assert_eq!(found["model"], Value::Null);
        assert_eq!(found["channels"], Value::Null);
        assert_eq!(found["sign_in"], sign_in);
    }
}

#[laravel::test]
async fn f022_as2_2_a_meter_without_a_password_set_needs_no_sign_in(app: Application) {
    let t = Adding::new(&app).await;
    let wired = t.put(FAKE_OWN_PASSWORD, IP, MAC, "");
    assert_eq!(t.found_at(IP).await["sign_in"], "none");
    wired.set(|m| m.password = "own-password".into());
    assert_eq!(t.found_at(IP).await["sign_in"], "password");
}

#[laravel::test]
async fn f022_as2_2_the_page_gets_what_was_found_once(app: Application) {
    let t = Adding::new(&app).await;
    let none = t.sent("scan", &[]).await;
    none.assert_redirect_to(&t.meters);
    let page = t.page_after(&none).await;
    page.assert_inertia()
        .component("Meters")
        .flash("scan", json!({ "found": [] }));

    t.put_plug(IP, MAC);
    let scanned = t.sent("scan", &[]).await;
    let page = t.page_after(&scanned).await;
    page.assert_inertia()
        .flash("scan", json!({ "found": t.found().await }));
    page.assert_dont_see(PASSWORD);
    let again = t.page_after(&page).await;
    again.assert_inertia().missing_flash("scan");
}

#[laravel::test]
async fn f022_as2_11_an_address_gives_the_same_as_the_scan(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    t.put(FAKE_TWO_CHANNELS, IP2, MAC2, "own-password")
        .set(|m| m.name = Some("Dryers".into()));
    let theirs = t.other_maker();
    theirs.add(IP3, MeterState::of(FAKE_NO_SIGN_IN, MAC3, ""));
    // Another maker's word that it is no meter counts for nothing.
    t.k.lan.something_else(IP3);

    let found = t.found().await;
    assert_eq!(found.len(), 3, "{found:?}");
    for (ip, found) in [IP, IP2, IP3].into_iter().zip(found) {
        assert_eq!(t.found_at(ip).await, found);
    }
}

#[laravel::test]
async fn f022_as2_11_an_address_finds_what_the_scan_cannot_reach(app: Application) {
    let t = Adding::new(&app).await;
    let far = "192.168.5.20";
    t.put_plug(far, MAC);
    t.k.lan.beyond_broadcast(far);
    assert_eq!(t.found().await, Vec::<Value>::new());
    assert_eq!(t.found_at(far).await["mac"], MAC);

    let typed = t.sent("scan", &[("ip", " 192.168.5.20 ")]).await;
    typed.assert_redirect_to(&t.meters);
    let page = t.page_after(&typed).await;
    page.assert_inertia()
        .flash("scan", json!({ "found": [t.found_at(far).await] }));
}

#[laravel::test]
async fn f022_as2_12_nothing_answers_at_the_address(app: Application) {
    let t = Adding::new(&app).await;
    let says =
        format!("Nothing answers at {NOWHERE}. Check that the meter is on and on the network.");
    let refused = t.nothing_found_at(NOWHERE).await;
    assert_eq!(refused.is(), (422, "nothing_there"));
    assert_eq!(refused.on("ip"), says);

    let typed = t.sent("scan", &[("ip", NOWHERE)]).await;
    let page = t.page_after(&typed).await;
    page.assert_inertia()
        .component("Meters")
        .equals("errors._code", "nothing_there")
        .equals("errors.ip", says)
        .missing_flash("scan");
}

#[laravel::test]
async fn f022_as2_13_something_else_at_the_address_is_not_a_meter(app: Application) {
    let t = Adding::new(&app).await;
    t.other_maker();
    t.k.lan.something_else(IP);
    let refused = t.nothing_found_at(IP).await;
    assert_eq!(refused.is(), (422, "not_a_meter"));
    assert_eq!(
        refused.on("ip"),
        format!("Something answers at {IP}, but it is not a meter this program knows.")
    );
    assert_eq!(t.found().await, Vec::<Value>::new());
}

#[laravel::test]
async fn f022_as2_13_an_unsupported_model_is_listed_by_its_name(app: Application) {
    let t = Adding::new(&app).await;
    t.put("X1", IP, MAC, "");
    let found = t.found_at(IP).await;
    assert_eq!(found["support"], "not_yet");
    assert_eq!(found["maker"], "Simulated");
    assert_eq!(found["model"], "X1");
    assert_eq!(t.found().await, [found]);
}

#[laravel::test]
async fn f022_as2_14_a_meter_of_the_shop_is_listed_with_its_machines(app: Application) {
    let t = Adding::new(&app).await;
    let (one, two) = (t.machine("Washer 1").await, t.machine("Washer 2").await);
    let fitted = t.had(&t.k.shop, MAC, IP, &[&two, &one]).await;
    let free = t.had(&t.k.shop, MAC2, IP2, &[]).await;
    t.put_plug(IP, MAC);
    t.put_plug(IP2, MAC2);

    let has =
        |meter: &Meter, machines: &[&str]| json!({ "meter_id": meter.id, "machines": machines });
    let at = t.found_at(IP).await;
    assert_eq!(at["registered"], has(&fitted, &["Washer 2", "Washer 1"]));
    let found = t.found().await;
    assert_eq!(found[0], at);
    assert_eq!(found[1]["registered"], has(&free, &[]));
}

#[laravel::test]
async fn f022_as2_14_a_meter_of_another_shop_is_told_without_a_name(app: Application) {
    let t = Adding::new(&app).await;
    let other = Shop::factory().create().await.unwrap();
    let theirs = Machine::factory().recycle(&other).create().await.unwrap();
    let meter = t.had(&other, MAC, IP2, &[&theirs]).await;
    t.put_plug(IP, MAC);

    let r = t.scan(json!({ "ip": IP })).await;
    r.assert_ok();
    assert_eq!(r.json()[0]["registered"], json!({ "other_shop": true }));
    for secret in [&theirs.name, &other.name, &meter.id.to_string()] {
        r.assert_dont_see(secret);
    }
    assert_eq!(t.found().await[0], r.json()[0]);
    assert_eq!(t.meter(MAC).await.last_ip.as_deref(), Some(IP2), "not ours");
}

#[laravel::test]
async fn f022_as2_14_a_meter_of_the_shop_gets_the_address_it_is_found_at(app: Application) {
    let t = Adding::new(&app).await;
    let meter = t.had(&t.k.shop, MAC, "192.168.1.40", &[&t.machine]).await;
    t.put_plug(IP, MAC);
    let moved = async |times: usize, old: &str, new: &str| {
        assert_eq!(t.meter(MAC).await.last_ip.as_deref(), Some(new));
        let history = history_of("meter").await;
        assert_eq!(history.len(), times, "one entry for each move");
        assert_eq!(history[0].action, "address_change");
        assert_eq!(history[0].entity_id, meter.id);
        assert_eq!(data(&history[0]), json!({ "old": old, "new": new }));
        let events = Event::query()
            .filter(Event::meter_id.eq(meter.id))
            .filter(Event::kind.eq(EventKind::AddressChanged));
        assert_eq!(events.get().await.unwrap().len(), times);
    };

    for _ in 0..2 {
        t.found().await;
        moved(1, "192.168.1.40", IP).await;
    }
    let far = "192.168.5.20";
    t.k.lan.move_meter(IP, far);
    t.k.lan.beyond_broadcast(far);
    for _ in 0..2 {
        t.found_at(far).await;
        moved(2, IP, far).await;
    }
    t.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f022_as2_11_only_private_addresses_are_asked(app: Application) {
    let t = Adding::new(&app).await;
    for ip in ["10.0.0.5", "172.16.0.1", "172.31.255.254", "192.168.0.7"] {
        t.put_plug(ip, MAC);
        assert_eq!(t.found_at(ip).await["ip"], ip);
        t.k.lan.remove(ip);
    }
    for ip in [
        "8.8.8.8",
        "172.32.0.1",
        "192.169.1.1",
        "127.0.0.1",
        "0.0.0.0",
        "255.255.255.255",
        "224.0.0.251",
        "192.168.1.300",
        "192.168.1",
        "192.168.1.20:80",
        "192.168.1.20/shelly",
        "fd00::1",
        "::ffff:192.168.1.20",
        "meter.local",
    ] {
        t.put_plug(ip, MAC2);
        let refused = t.nothing_found_at(ip).await;
        assert_eq!(refused.status, 422, "{ip}: {refused:?}");
        assert_eq!(refused.on("ip"), NOT_OF_THE_SHOP, "{ip}");
        t.k.lan.remove(ip);
    }
}

#[laravel::test]
async fn f022_as2_2_one_scan_at_a_time(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    t.k.lan.hold_scans(true);
    let (first, (api, page)) = tokio::join!(t.scan(json!({})), async {
        let deadline = Instant::now() + Duration::from_secs(5);
        while t.k.lan.scans_held() == 0 && Instant::now() < deadline {
            tokio::task::yield_now().await;
        }
        let api = t.scan(json!({})).await;
        let sent = t.sent("scan", &[]).await;
        t.k.lan.hold_scans(false);
        (api, t.page_after(&sent).await)
    });
    first.assert_ok();
    api.assert_status(409);
    assert_eq!(api.json()["error"], "scan_running");
    page.assert_inertia()
        .equals("errors._code", "scan_running")
        .has("errors._form");
    assert_eq!(t.found().await.len(), 1, "the next one may");
}

/// `tests/contract_meter_finder.rs` has the answer that is too slow.
#[tokio::test]
async fn f022_as2_13_an_answer_that_is_too_long_is_not_a_meter() {
    let meter = FakeShelly::start("plus_1pm", None).await;
    let finder = ShellyFinder::on(meter.network(), meter.port());
    let at = async || {
        finder
            .identify(&meter.address(), Duration::from_secs(5))
            .await
    };

    meter.set(|s| s.about["more"] = "x".repeat(1_000).into());
    assert!(matches!(at().await, Identified::Found(_)));
    meter.set(|s| s.about["more"] = "x".repeat(70_000).into());
    assert_eq!(at().await, Identified::SomethingElse);
}
