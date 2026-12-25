//! 017 US3: the tablets and the people of the shop go on after its data was rebuilt.

#[path = "f017_common/calls.rs"]
mod calls;
#[path = "f017_common/rebuild.rs"]
mod common;

use std::time::{Duration, Instant};

use app::actions::enrolments;
use app::support::now_ms;
use calls::{call, contact, contact_of, look, now};
use common::on_file::{self, PROGRAM};
use common::tablet::f013::f010::{PASSWORD, PHONE_TOKEN};
use common::tablet::f013::{self as f013_common, SECOND_TOKEN, Signed, key, opening, sign_in};
use common::{Computer, LOST_TOKEN, busy_shop, texts};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DEVICES: &str = "SELECT id || ' ' || name FROM phones ORDER BY name";

const SHIFT: &str = "/shifts/current";

/// The first record number that the first tablet has not used yet.
const NEXT: i64 = 22;
/// The record that opened the shift that is still open.
const OPEN_SHIFT: i64 = 11;

fn rebuild(shop: &Computer) {
    let mut command = shop.command(PROGRAM);
    let out = command.args(["wattlark:rebuild", "--yes"]).output();
    let out = out.unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
}

/// Ana on the first tablet, before the rebuild.
async fn ana_at(shop: &Computer) -> Signed {
    let app = shop.app();
    app.scope(async || sign_in(&app, "ana").await).await
}

async fn sachet(shop: &Computer, shift: i64) -> Value {
    let id = "SELECT id FROM catalogue_items WHERE name = 'Detergent sachet'";
    let id = &texts(&shop.database(), id).await[0];
    json!({
        "shift": { "key": key(shift) },
        "payment": "cash",
        "lines": [{ "item_id": id, "quantity": 1, "shown_minor": 1_500 }],
    })
}

/// What becomes of `record`, sent while `ana` waits for it or later by itself.
async fn sent(server: &on_file::Running, ana: &Signed, attended: bool, record: Value) -> Value {
    let records = json!({ "attended": attended, "records": [record] });
    let token = attended.then_some(ana.token.as_str());
    let (status, answer) = call(server, "/records", token, records).await;
    assert_eq!(status, 200, "{answer}");
    answer["results"][0].clone()
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_1_every_tablet_goes_on_as_the_device_it_was() {
    let shop = busy_shop().await;
    let before = shop.start(0).await;
    let (address, fingerprint) = (before.address, before.fingerprint.clone());
    let (_, first) = contact_of(&before, PHONE_TOKEN).await;
    before.stop().await;
    let devices = texts(&shop.database(), DEVICES).await;
    rebuild(&shop);
    assert_eq!(texts(&shop.database(), DEVICES).await, devices);

    let after = shop.start(address.port()).await;
    assert_eq!((after.address, &after.fingerprint), (address, &fingerprint));
    let (status, standing) = contact_of(&after, PHONE_TOKEN).await;
    assert_eq!((status, &standing["revoked"]), (200, &json!(false)));
    assert_eq!(standing["through"], first["through"], "{standing}");
    // It was not on while the data was rebuilt, and nobody touched it.
    let (status, standing) = contact_of(&after, SECOND_TOKEN).await;
    assert_eq!((status, &standing["revoked"]), (200, &json!(false)));
    let (_, standing) = contact_of(&after, LOST_TOKEN).await;
    assert_eq!(standing["revoked"], true, "{standing}");
    after.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_1_a_code_from_before_is_refused() {
    let shop = busy_shop().await;
    let app = shop.app();
    let owner = "SELECT id FROM users WHERE username = 'owner'";
    let owner = texts(&shop.database(), owner).await[0].parse().unwrap();
    let of_shop = "SELECT shop_id FROM phones WHERE name = 'Counter phone'";
    let of_shop = texts(&shop.database(), of_shop).await[0].parse().unwrap();
    let make = async || enrolments::create(owner, of_shop, "Third tablet", now_ms()).await;
    let (_, code) = app.scope(make).await.unwrap();
    drop(app);
    rebuild(&shop);

    let after = shop.start(0).await;
    let asked = json!({ "code": code, "app_version": 6 });
    let (status, answer) = call(&after, "/enrolments", None, asked).await;
    assert_eq!(status, 422, "{answer}");
    assert_eq!(texts(&shop.database(), DEVICES).await.len(), 3);
    after.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_3_who_was_signed_in_still_is() {
    let shop = busy_shop().await;
    let ana = ana_at(&shop).await;
    rebuild(&shop);

    let after = shop.start(0).await;
    let (_, standing) = contact(&after, &ana).await;
    assert_eq!(
        (&standing["sign_in"], &standing["session"]),
        (&json!("live"), &json!("live")),
        "{standing}"
    );
    let (status, me) = look(&after, "/me", &ana.token).await;
    assert_eq!(status, 200, "{me}");
    let opened = ana.record(NEXT, "shift_open", now(&after).await, opening());
    let opened = sent(&after, &ana, false, opened).await;
    assert_eq!(opened["result"], "stored", "{opened}");
    after.stop().await;
}

/// The tablet made it while no server answered, and nobody knew of it when the data was rebuilt.
#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_3_a_late_record_from_before_is_kept() {
    let shop = busy_shop().await;
    let ana = ana_at(&shop).await;
    let made_ms = shop.app().scope(async || now_ms()).await;
    let sale = ana.record(NEXT, "sale", made_ms, sachet(&shop, OPEN_SHIFT).await);
    rebuild(&shop);

    let after = shop.start(0).await;
    // Its shift is only in the copy, so what to do with it is for the owner to say.
    let kept = sent(&after, &ana, false, sale).await;
    assert_eq!(kept["result"], "held", "{kept}");
    let held = "SELECT seq || ' ' || kind FROM phone_records WHERE outcome = 'held'";
    let held = texts(&shop.database(), held).await;
    assert_eq!(held, [format!("{NEXT} sale")]);
    let (_, standing) = contact(&after, &ana).await;
    assert_eq!(standing["through"], NEXT, "{standing}");
    after.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_3_the_shift_from_before_is_gone_and_a_new_one_sells() {
    let shop = busy_shop().await;
    let ana = ana_at(&shop).await;
    let before = shop.start(0).await;
    assert_eq!(look(&before, SHIFT, &ana.token).await.0, 200);
    before.stop().await;
    rebuild(&shop);

    let after = shop.start(0).await;
    assert_eq!(look(&after, SHIFT, &ana.token).await.0, 404);
    let now = now(&after).await;
    let old = ana.record(NEXT, "sale", now, sachet(&shop, OPEN_SHIFT).await);
    let refused = sent(&after, &ana, true, old).await;
    assert_eq!(refused["body"]["code"], "no_open_shift", "{refused}");

    let opened = ana.record(NEXT, "shift_open", now, opening());
    assert_eq!(sent(&after, &ana, true, opened).await["result"], "stored");
    let sale = ana.record(NEXT + 1, "sale", now, sachet(&shop, NEXT).await);
    let sold = sent(&after, &ana, true, sale).await;
    assert_eq!(sold["result"], "stored", "{sold}");
    after.stop().await;
}

/// It asks only when the number is another than the one it has, which may be any from before: a
/// tablet that missed the last changes must not take its old payment codes for the present ones.
#[tokio::test(flavor = "multi_thread")]
async fn f017_as3_7_a_tablet_asks_for_the_payment_methods_again() {
    let shop = busy_shop().await;
    let ana = ana_at(&shop).await;
    let before = shop.start(0).await;
    let (_, known) = look(&before, "/payment-methods", &ana.token).await;
    before.stop().await;
    rebuild(&shop);

    let after = shop.start(0).await;
    let (_, standing) = contact(&after, &ana).await;
    let revision = standing["methods_revision"].as_i64().unwrap();
    assert!(revision > known["revision"].as_i64().unwrap(), "{revision}");
    let (_, methods) = look(&after, "/payment-methods", &ana.token).await;
    assert_eq!(methods["revision"], revision);
    assert_eq!(methods["methods"], known["methods"]);
    after.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f017_sc004_a_minute_after_the_start_the_shop_works() {
    let shop = busy_shop().await;
    let ana = ana_at(&shop).await;
    rebuild(&shop);

    let started = Instant::now();
    let after = shop.start(0).await;
    let owner = json!({ "username": "owner", "password": PASSWORD });
    let signed_in = after.app.post("/api/login").json(owner).await;
    signed_in.assert_successful();
    assert_eq!(contact(&after, &ana).await.0, 200);
    let now = now(&after).await;
    let opened = ana.record(NEXT, "shift_open", now, opening());
    assert_eq!(sent(&after, &ana, true, opened).await["result"], "stored");
    let sale = ana.record(NEXT + 1, "sale", now, sachet(&shop, NEXT).await);
    assert_eq!(sent(&after, &ana, true, sale).await["result"], "stored");
    let took = started.elapsed();
    assert!(took < Duration::from_secs(60), "{took:?}");
    after.stop().await;
}
