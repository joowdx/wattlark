//! The machine that a new meter with one channel is fitted to.

use app::models::{Fitting, Machine, Shop};
use app::support::fake::{FAKE_OWN_PASSWORD, FAKE_TWO_CHANNELS, MeterState, channel_of};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::f022_adding::adding::{Adding, history_of};
use crate::f022_adding::common::data;
use crate::f022_adding::common::meter_shop::{IP, MAC, MAC2};
use crate::f022_adding::common::{PASSWORD, USERNAME};
use crate::f022_adding::{NEW_LOGIN, NEW_PASSWORD, OWN_PASSWORD, body};

#[laravel::test]
async fn f022_as2_5_only_a_machine_in_use_of_the_shop_is_taken(app: Application) {
    let t = Adding::new(&app).await;
    t.put_plug(IP, MAC);
    let other = Shop::factory().create().await.unwrap();
    let theirs = Machine::factory().recycle(&other).create().await.unwrap();
    let retired = Machine::factory()
        .recycle(&t.k.shop)
        .state(|m, _| m.active(false))
        .create()
        .await
        .unwrap();
    for machine in [theirs, retired] {
        let fit = json!({ "account_id": t.account.id, "machine_id": machine.id });
        let refused = t.refused(body(MAC, fit)).await;
        assert_eq!(refused.status, 422, "{refused:?}");
        refused.on("machine_id");
    }
}

#[laravel::test]
async fn f022_as2_5_a_machine_moves_to_the_new_meter_only_when_confirmed(app: Application) {
    let t = Adding::new(&app).await;
    let old = t.had(&t.k.shop, MAC2, "192.168.1.51", &[&t.machine]).await;
    t.put_plug(IP, MAC);
    let fit = |sure: bool| {
        let more = json!({ "account_id": t.account.id, "machine_id": t.machine.id, "move": sure });
        body(MAC, more)
    };

    let refused = t.refused(fit(false)).await;
    assert_eq!(refused.is(), (409, "machine_taken"));
    let says = refused.on("machine_id");
    assert!(says.contains("Simulated P110M"), "names the meter: {says}");

    t.k.clock.advance(1000);
    let added = t.added(fit(true)).await;
    assert_eq!(added["channels"][0]["machine_id"], json!(t.machine.id));
    let channel = added["channels"][0]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let left = Fitting::query()
        .filter(Fitting::channel_id.eq(channel_of(old.id, 1)))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(left.to_ms, Some(t.k.now()));
    let now = Fitting::open_for_machine(t.machine.id).await.unwrap();
    let now = now.expect("fitted");
    assert_eq!((now.channel_id, now.from_ms), (channel, t.k.now()));

    let entry = &history_of("assignment").await[0];
    assert_eq!((entry.action.as_str(), entry.entity_id), ("assign", now.id));
    assert_eq!(data(entry)["machine_id"], json!(t.machine.id));
    assert_eq!(data(entry)["channel_id"], json!(channel));
}

/// The sign-in is taken, and what goes with it is not saved without the meter.
#[laravel::test]
async fn f022_as2_6_a_taken_machine_keeps_the_account_as_it_was(app: Application) {
    let t = Adding::new(&app).await;
    t.had(&t.k.shop, MAC2, "192.168.1.51", &[&t.machine]).await;
    let machine = t.machine.id;

    t.k.lan
        .add(IP, MeterState::new(MAC, NEW_LOGIN, NEW_PASSWORD));
    let new = json!({ "username": NEW_LOGIN, "password": NEW_PASSWORD, "machine_id": machine });
    assert_eq!(t.refused(body(MAC, new)).await.is(), (409, "machine_taken"));

    t.k.lan.add(IP, MeterState::new(MAC, USERNAME, "changed"));
    let changed =
        json!({ "account_id": t.account.id, "password": "changed", "machine_id": machine });
    let refused = t.refused(body(MAC, changed)).await;
    assert_eq!(refused.is(), (409, "machine_taken"));
    assert_eq!(t.password_of(&t.account_of(USERNAME).await), PASSWORD);

    t.put(FAKE_OWN_PASSWORD, IP, MAC, OWN_PASSWORD);
    let own = json!({ "password": OWN_PASSWORD, "machine_id": machine });
    assert_eq!(t.refused(body(MAC, own)).await.is(), (409, "machine_taken"));
}

#[laravel::test]
async fn f022_as2_4_a_machine_only_counts_for_one_channel(app: Application) {
    let t = Adding::new(&app).await;
    t.put(FAKE_TWO_CHANNELS, IP, MAC, OWN_PASSWORD);
    let more = json!({ "password": OWN_PASSWORD, "machine_id": t.machine.id });
    let added = t.added(body(MAC, more)).await;
    for channel in added["channels"].as_array().unwrap() {
        assert_eq!(channel["machine_id"], Value::Null);
    }
    assert!(Fitting::open_in_shop(t.k.shop.id).await.unwrap().is_empty());
}

#[laravel::test]
async fn f022_as2_5_the_page_comes_back_with_the_meter_added(app: Application) {
    let t = Adding::new(&app).await;
    let (account, machine) = (t.account.id.to_string(), t.machine.id.to_string());
    for (mac, machine, says) in [
        (
            MAC,
            machine.as_str(),
            format!("Meter added to {}.", t.machine.name),
        ),
        (MAC2, "", "Meter added.".to_owned()),
    ] {
        t.put_plug(IP, mac);
        let form = [
            ("mac", mac),
            ("ip", IP),
            ("account_id", account.as_str()),
            ("machine_id", machine),
            ("move", "false"),
        ];
        let sent = t.sent("meters", &form).await;
        t.k.recorder.stop_all().await;
        sent.assert_redirect_to(&t.meters);
        let page = t.page_after(&sent).await;
        page.assert_inertia().flash("success", says);
        page.assert_dont_see(PASSWORD);
    }
}
