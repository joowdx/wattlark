//! 013 AS6-3: two shifts at once, because a tablet opened one without the server (research R13). Both
//! are stored with their own float and count, and each names the other.

use crate::f013_common;

use app::models::Shift;
use app::support::now_ms;
use f013_common::f010::{Kit, PHONE_TOKEN, api_get, refused};
use f013_common::{
    MINUTE, SECOND_TOKEN, ask, counted, hour_of_two, only, opening, outcomes, outcomes_from,
    owner_closes, owner_sells, sachets, shift_of, sign_in, sign_in_on,
};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

async fn page(app: &Application, kit: &Kit, path: String) -> AssertablePage {
    app.get(path)
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
}

async fn shift_page(app: &Application, kit: &Kit, shift: &Shift) -> AssertablePage {
    page(app, kit, format!("/shifts/{}", shift.id)).await
}

#[laravel::test]
async fn f013_as6_3_two_tablets_each_opened_a_shift_offline(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let one = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
        ana.record(3, "shift_close", from + 20 * MINUTE, counted(1, 53_000)),
    ];
    let other = [
        ben.record(
            101,
            "shift_open",
            from + 5 * MINUTE,
            json!({ "opening_float_minor": 20_000 }),
        ),
        ben.record(102, "sale", from + 6 * MINUTE, sachets(&kit, 101)),
        ben.record(103, "shift_close", from + 30 * MINUTE, counted(101, 22_000)),
    ];
    let all = ["stored"; 3];
    assert_eq!(outcomes(&app, &one).await, all);
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &other).await, all);
    let (hers, his) = (shift_of(1).await, shift_of(101).await);
    // Hers was closed before his arrived: the times still cross, so both pages say so.
    assert_eq!(his.overlaps_id, None);
    shift_page(&app, &kit, &hers)
        .await
        .equals("shift.expected.minor", 53_000)
        .equals("shift.difference.minor", 0)
        .has_count("shift.overlaps", 1)
        .equals("shift.overlaps.0.id", json!(his.id))
        .equals("shift.overlaps.0.attendant", "ben")
        .equals("shift.overlaps.0.from_ms", from + 5 * MINUTE)
        .equals("shift.overlaps.0.to_ms", from + 20 * MINUTE);
    shift_page(&app, &kit, &his)
        .await
        .equals("shift.float.minor", 20_000)
        .equals("shift.expected.minor", 23_000)
        .equals("shift.difference.minor", -1_000)
        .equals("shift.overlaps.0.id", json!(hers.id));
    page(&app, &kit, format!("/shops/{}/shifts", kit.pos.shop.id))
        .await
        .equals("shifts.0.overlaps.0.attendant", "ana")
        .equals("shifts.1.overlaps.0.attendant", "ben");
}

#[laravel::test]
async fn f013_as6_3_one_opened_offline_while_another_was_open_on_the_server(app: Application) {
    let (kit, ana, ben, _) = hour_of_two(&app, "ben").await;
    let opened = ask(
        &app,
        &ana.token,
        &ana.record(1, "shift_open", now_ms(), opening()),
    )
    .await;
    only(&opened, "stored");
    let hers = shift_of(1).await;
    app.travel(20.minutes());
    let from = now_ms() - 10 * MINUTE;
    let theirs = [
        ben.record(101, "shift_open", from, opening()),
        ben.record(102, "sale", from + MINUTE, sachets(&kit, 101)),
    ];
    let stored = outcomes_from(&app, SECOND_TOKEN, &theirs).await;
    assert_eq!(stored, ["stored", "stored"]);
    let his = shift_of(101).await;
    assert_eq!(his.overlaps_id, Some(hers.id));
    shift_page(&app, &kit, &his)
        .await
        .equals("shift.closed_ms", json!(null))
        .equals("shift.cash.minor", 3_000)
        .equals("shift.overlaps.0.id", json!(hers.id))
        .equals("shift.overlaps.0.to_ms", json!(null));
}

/// Hers is open on the server, his came later with its own float.
async fn two_open(app: &Application) -> (Kit, Shift, Shift) {
    let (kit, ana, ben, from) = hour_of_two(app, "ben").await;
    let hers = [ana.record(1, "shift_open", from + 5 * MINUTE, opening())];
    assert_eq!(outcomes(app, &hers).await, ["stored"]);
    let his = [ben.record(101, "shift_open", from, opening())];
    assert_eq!(outcomes_from(app, SECOND_TOKEN, &his).await, ["stored"]);
    (kit, shift_of(1).await, shift_of(101).await)
}

#[laravel::test]
async fn f013_as6_3_an_owners_sale_goes_into_the_shift_that_was_open_first(app: Application) {
    let (kit, hers, his) = two_open(&app).await;
    let counter = format!("/shops/{}/counter", kit.pos.shop.id);
    page(&app, &kit, counter.clone())
        .await
        .equals("open_shift.id", json!(hers.id))
        .equals("open_shift.attendant", "ana")
        .equals("open_shift.others", json!(["ben"]));
    let sale = owner_sells(&kit, Some(&hers)).await;
    assert_eq!(sale.shift_id, Some(hers.id));
    owner_closes(&kit, &hers, 51_500).await;
    page(&app, &kit, counter)
        .await
        .equals("open_shift.id", json!(his.id))
        .equals("open_shift.others", json!([]));
}

#[laravel::test]
async fn f013_as6_3_the_app_shows_an_attendant_their_own_open_shift(app: Application) {
    let (kit, hers, his) = two_open(&app).await;
    let ana = sign_in(&app, "ana").await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    for (signed, own) in [(&ana, &hers), (&ben, &his)] {
        let me = api_get(&app, "/me", &signed.token).await;
        me.assert_ok();
        assert_eq!(me.json()["open_shift"]["id"], json!(own.id));
        let shift = api_get(&app, "/shifts/current", &signed.token).await;
        shift.assert_ok();
        assert_eq!(shift.json()["id"], json!(own.id));
    }
    // Each sells into their own.
    let sale = ana.record(2, "sale", now_ms(), sachets(&kit, 1));
    only(&ask(&app, &ana.token, &sale).await, "stored");
    // Both have the shift open on the owner's list of attendants.
    page(&app, &kit, format!("/shops/{}/attendants", kit.pos.shop.id))
        .await
        .equals("attendants.0.open_shift", true)
        .equals("attendants.1.open_shift", true);
}

#[laravel::test]
async fn f013_an_opening_is_still_refused_while_its_attendant_waits(app: Application) {
    let (kit, hers, _) = two_open(&app).await;
    owner_closes(&kit, &hers, 50_000).await;
    let ana = sign_in(&app, "ana").await;
    let float = json!({ "opening_float_minor": 0 });
    refused(&app, &ana.token, "shift_open", float, "shift_open").await;
}

/// One attendant who worked on two tablets: each tablet goes on with the shift it opened.
#[laravel::test]
async fn f013_each_tablet_shows_the_shift_it_opened(app: Application) {
    let (_, ana, there, from) = hour_of_two(&app, "ana").await;
    let first = [ana.record(1, "shift_open", from, opening())];
    assert_eq!(outcomes(&app, &first).await, ["stored"]);
    let second = [there.record(101, "shift_open", from + MINUTE, opening())];
    assert_eq!(outcomes_from(&app, SECOND_TOKEN, &second).await, ["stored"]);
    for (token, seq) in [(PHONE_TOKEN, 1), (SECOND_TOKEN, 101)] {
        let signed = sign_in_on(&app, token, "ana").await;
        let me = api_get(&app, "/me", &signed.token).await;
        assert_eq!(me.json()["open_shift"]["id"], json!(shift_of(seq).await.id));
    }
}
