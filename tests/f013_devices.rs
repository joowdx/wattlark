//! 013 AS6-6 and data-model.md "Worked out when read": what the owner is told about a tablet that was,
//! or is, without contact.

mod f013_common;

use app::actions::phones;
use app::models::{Phone, PhoneSession, PhoneStretch};
use app::support::now_ms;
use f013_common::f010::{Kit, PHONE_TOKEN, kit};
use f013_common::{
    MINUTE, contact, counted, hour, opening, outcomes, sachets, second_tablet, shift_of, sign_in,
};
use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

async fn page(app: &Application, kit: &Kit, path: String) -> AssertablePage {
    app.get(path)
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
}

async fn devices(app: &Application, kit: &Kit) -> AssertablePage {
    page(app, kit, format!("/shops/{}/phones", kit.pos.shop.id)).await
}

/// The tablets that every page of the shop says are offline and may bring more.
async fn offline(app: &Application, kit: &Kit) -> Value {
    let page = devices(app, kit).await;
    page.prop("offlineDevices").cloned().unwrap_or_default()
}

async fn stretch(phone: &Phone, from_ms: i64, to_ms: i64) {
    create!(PhoneStretch {
        shop_id: phone.shop_id,
        phone_id: phone.id,
        from_ms: from_ms,
        to_ms: to_ms,
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn f013_as6_6_each_tablet_shows_its_last_contact_what_waits_and_when_it_was_away(
    app: Application,
) {
    let kit = kit().await;
    second_tablet(&kit).await;
    let first = now_ms();
    contact(&app, true, 0, None).await.assert_ok();
    devices(&app, &kit)
        .await
        .equals("phones.0.online", true)
        .equals("phones.0.waiting", 0)
        .equals("phones.0.offline", json!([]))
        // Enrolled and never heard of since: neither online nor away.
        .equals("phones.1.online", false)
        .equals("phones.1.last_seen_ms", json!(null));

    app.travel(90.minutes());
    devices(&app, &kit).await.equals("phones.0.online", false);
    let back = now_ms();
    contact(&app, true, 3, None).await.assert_ok();

    let page = devices(&app, &kit).await;
    page.equals("phones.0.online", true)
        .equals("phones.0.waiting", 3)
        .has_count("phones.0.offline", 1);
    let near = |path: &str, wanted: i64| {
        let ms = page.prop(path).and_then(Value::as_i64).unwrap();
        assert!((ms - wanted).abs() < 5_000, "{path}: {ms}, not {wanted}");
    };
    near("phones.0.last_seen_ms", back);
    near("phones.0.offline.0.from_ms", first);
    near("phones.0.offline.0.to_ms", back);
}

#[laravel::test]
async fn f013_as6_6_the_last_ten_times_away_are_listed_newest_first(app: Application) {
    let kit = kit().await;
    let from = now_ms() - 600 * MINUTE;
    for n in 0..12 {
        let start = from + n * 40 * MINUTE;
        stretch(&kit.phone, start, start + 20 * MINUTE).await;
    }
    devices(&app, &kit)
        .await
        .has_count("phones.0.offline", 10)
        .equals("phones.0.offline.0.from_ms", from + 11 * 40 * MINUTE)
        .equals("phones.0.offline.9.from_ms", from + 2 * 40 * MINUTE);
}

#[laravel::test]
async fn f013_as6_6_records_with_an_uncertain_time_are_counted(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let mut unsure = ana.record(2, "sale", from + MINUTE, sachets(&kit, 1));
    unsure["time_certain"] = json!(false);
    let records = [ana.record(1, "shift_open", from, opening()), unsure];
    assert_eq!(outcomes(&app, &records).await, ["stored", "stored"]);
    devices(&app, &kit).await.equals("phones.0.uncertain", 1);
}

#[laravel::test]
async fn f013_a_tablet_away_may_bring_more_while_it_has_a_reason_to(app: Application) {
    let kit = kit().await;
    contact(&app, true, 0, None).await.assert_ok();
    let seen = Phone::find_or_fail(kit.phone.id)
        .await
        .unwrap()
        .last_seen_ms;
    assert_eq!(offline(&app, &kit).await, json!([]));
    app.travel(5.minutes());
    // Away, but with nobody signed in, nothing waiting and no shift there is nothing to bring.
    assert_eq!(offline(&app, &kit).await, json!([]));

    let ana = sign_in(&app, "ana").await;
    contact(&app, true, 0, Some(ana.sign_in)).await.assert_ok();
    assert_eq!(offline(&app, &kit).await, json!([]));
    app.travel(5.minutes());
    let away = offline(&app, &kit).await;
    assert_eq!(away[0]["name"], json!("Counter phone"));
    assert_eq!(away[0]["waiting"], json!(0));
    assert!(away[0]["last_seen_ms"].as_i64() > seen);

    // Signed out, with an open shift; then with that closed too.
    let from = now_ms() - 4 * MINUTE;
    let open = [ana.record(1, "shift_open", from, opening())];
    assert_eq!(outcomes(&app, &open).await, ["stored"]);
    for session in PhoneSession::query().get().await.unwrap() {
        laravel::db::query!("UPDATE phone_sessions SET ended_ms = {from}, end_reason = 'signed_out' WHERE id = {session.id}")
            .update()
            .await
            .unwrap();
    }
    contact(&app, true, 0, None).await.assert_ok();
    app.travel(5.minutes());
    assert_eq!(offline(&app, &kit).await.as_array().unwrap().len(), 1);
    let closing = [ana.record(2, "shift_close", from + MINUTE, counted(1, 50_000))];
    assert_eq!(outcomes(&app, &closing).await, ["stored"]);
    contact(&app, true, 0, None).await.assert_ok();
    app.travel(5.minutes());
    assert_eq!(offline(&app, &kit).await, json!([]));

    // Records that wait are reason enough, until the tablet is revoked.
    contact(&app, true, 2, None).await.assert_ok();
    app.travel(5.minutes());
    assert_eq!(offline(&app, &kit).await[0]["waiting"], json!(2));
    phones::revoke(kit.pos.owner.id, &kit.phone, now_ms())
        .await
        .unwrap();
    assert_eq!(offline(&app, &kit).await, json!([]));
}

#[laravel::test]
async fn f013_every_page_shares_how_many_records_are_held(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let page = devices(&app, &kit).await;
    page.equals("heldRecords", json!({ "waiting": 0, "ever": false }));
    // The second closing of one shift is held.
    let records = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "shift_close", from + MINUTE, counted(1, 50_000)),
        ana.record(3, "shift_close", from + 2 * MINUTE, counted(1, 50_000)),
    ];
    let expected = ["stored", "stored", "shift_already_closed"];
    assert_eq!(outcomes(&app, &records).await, expected);
    devices(&app, &kit)
        .await
        .equals("heldRecords", json!({ "waiting": 1, "ever": true }));

    let id = app::models::PhoneRecord::query()
        .filter(app::models::PhoneRecord::seq.eq(3))
        .first_or_fail()
        .await
        .unwrap()
        .id;
    let list = format!("/shops/{}/held-records", kit.pos.shop.id);
    app.post(format!("/held-records/{id}/decision"))
        .acting_as(&kit.pos.owner)
        .from(&list)
        .form([("outcome", "refuse"), ("reason", "Closed twice")])
        .await
        .assert_redirect_to(&list);
    devices(&app, &kit)
        .await
        .equals("heldRecords", json!({ "waiting": 0, "ever": true }));
}

#[laravel::test]
async fn f013_a_shift_names_the_times_its_tablet_was_away(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let records = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + 5 * MINUTE, sachets(&kit, 1)),
        ana.record(3, "sale", from + 6 * MINUTE, sachets(&kit, 1)),
        ana.record(4, "shift_close", from + 20 * MINUTE, counted(1, 56_000)),
    ];
    assert_eq!(outcomes(&app, &records).await, ["stored"; 4]);
    let back = second_tablet(&kit).await;
    // Before the shift, across its opening, inside it, after it, and another tablet's.
    stretch(&kit.phone, from - 30 * MINUTE, from - 20 * MINUTE).await;
    stretch(&kit.phone, from - 2 * MINUTE, from + 7 * MINUTE).await;
    stretch(&kit.phone, from + 10 * MINUTE, from + 12 * MINUTE).await;
    stretch(&kit.phone, from + 21 * MINUTE, from + 22 * MINUTE).await;
    stretch(&back, from + 5 * MINUTE, from + 15 * MINUTE).await;

    let expected = json!([
        { "device": "Counter phone", "from_ms": from - 2 * MINUTE, "to_ms": from + 7 * MINUTE,
          "late_sales": 2 },
        { "device": "Counter phone", "from_ms": from + 10 * MINUTE, "to_ms": from + 12 * MINUTE,
          "late_sales": 0 },
    ]);
    let shift = shift_of(1).await;
    page(&app, &kit, format!("/shifts/{}", shift.id))
        .await
        .equals("shift.offline", expected.clone());
    page(&app, &kit, format!("/shops/{}/shifts", kit.pos.shop.id))
        .await
        .equals("shifts.0.offline", expected);
    assert_eq!(
        kit.phone.id,
        Phone::by_token(PHONE_TOKEN).await.unwrap().unwrap().id
    );
}
