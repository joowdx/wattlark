//! 004 User Story 2: what the meter could not see is never shown as zero.

mod f003_common;
mod f004_common;

use app::models::{GapCause, Meter, Shift};
use f004_common::witness::Mark;
use f004_common::*;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn page(app: &Application, k: &Kit, shift: &Shift) -> laravel::inertia::AssertablePage {
    let page = k.page(app, &Kit::shift_url(shift)).await;
    page.component("Reconciliation/Index");
    page
}

fn stretches(row: &Value) -> Vec<Value> {
    row["stretches"].as_array().cloned().unwrap_or_default()
}

#[laravel::test]
async fn f004_as2_1_a_gap_gives_at_least_and_cannot_be_checked(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 4, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:20").await;
    k.cycle(&k.washer1, "11:30", "12:30").await;
    k.gap(
        &k.meters[0],
        "10:00",
        Some("11:00"),
        GapCause::MeterUnreachable,
    )
    .await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(w1["at_least"], true);
    assert_eq!(w1["counted_label"], "at least 2 counted");
    assert_eq!(w1["verdict"], "cannot_check");
    assert_eq!(
        w1["verdict_label"],
        "Cannot be checked: the meter could not see 1 h of this shift"
    );
    assert_eq!(w1["causes_label"], Value::Null);
    let gap = &stretches(&w1)[0];
    assert_eq!(
        (gap["from_ms"].clone(), gap["to_ms"].clone()),
        (json!(k.at("10:00")), json!(k.at("11:00")))
    );
    assert_eq!(gap["cause"], "meter_unreachable");
    assert_eq!(gap["shop_wide"], false);
    assert!(gap["cause_label"].as_str().is_some_and(|l| !l.is_empty()));
}

#[laravel::test]
async fn f004_as2_2_more_counted_than_sold_survives_a_gap(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    for (start, end) in [("08:20", "09:20"), ("09:30", "10:30"), ("10:40", "11:40")] {
        k.cycle(&k.washer1, start, end).await;
    }
    k.gap(&k.meters[0], "12:00", Some("12:30"), GapCause::MeterError)
        .await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["verdict"].clone(), w1["by"].clone()),
        (json!("more_counted"), json!(2))
    );
    assert_eq!(w1["at_least"], true);
    assert_eq!(stretches(&w1).len(), 1);
}

#[laravel::test]
async fn f004_as2_3_a_server_outage_is_listed_once_for_the_shop(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    for meter in &k.meters {
        k.gap(meter, "10:00", Some("10:20"), GapCause::ServerStopped)
            .await;
    }
    let s = k.close(&s, "14:00").await;

    let p = page(&app, &k, &s).await;
    let shop = p.prop("shop_stretches").cloned().expect("shop_stretches");
    assert_eq!(shop.as_array().map(Vec::len), Some(1), "{shop}");
    assert_eq!(
        (shop[0]["from_ms"].clone(), shop[0]["to_ms"].clone()),
        (json!(k.at("10:00")), json!(k.at("10:20")))
    );
    assert_eq!(shop[0]["cause"], "server_stopped");
    assert_eq!(shop[0]["shop_wide"], true);
    let all = rows(&p);
    assert_eq!(all.len(), 3);
    for r in all {
        assert_eq!(r["at_least"], true, "{r}");
        assert!(stretches(&r).is_empty(), "{r}");
    }
    assert_eq!(p.prop("totals").unwrap()["at_least"], true);
}

#[laravel::test]
async fn f004_as2_4_incomplete_and_gap_spanning_cycles_count_one_each_and_are_uncertain(
    app: Application,
) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 2, "08:10").await;
    k.cycle_marked(&k.washer1, "08:20", "09:00", &[Mark::Incomplete])
        .await;
    k.cycle_marked(&k.washer1, "09:30", "10:30", &[Mark::SpansGap])
        .await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["counted"].clone(), w1["uncertain_cycles"].clone()),
        (json!(2), json!(2))
    );
    assert_eq!(w1["verdict"], "matches");
}

#[laravel::test]
async fn f004_as2_5_boundary_uncertain_cycles_make_a_range(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 3, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:00").await;
    k.cycle_marked(&k.washer1, "09:10", "09:40", &[Mark::Boundary])
        .await;
    k.cycle_marked(&k.washer1, "09:41", "10:10", &[Mark::Boundary])
        .await;
    k.cycle(&k.washer1, "11:00", "12:00").await;
    k.sell(&s, &k.washer2, 2, "08:10").await;
    for (start, end) in [("08:20", "08:50"), ("08:51", "09:20"), ("09:21", "09:50")] {
        k.cycle_marked(&k.washer2, start, end, &[Mark::Boundary])
            .await;
    }
    k.cycle_marked(&k.dryer1, "08:20", "08:50", &[Mark::Boundary])
        .await;
    k.cycle_marked(&k.dryer1, "08:51", "09:20", &[Mark::Boundary])
        .await;
    let s = k.close(&s, "14:00").await;

    let p = page(&app, &k, &s).await;
    let w1 = row(&p, "Washer 1");
    assert_eq!(
        (w1["counted"].clone(), w1["counted_low"].clone()),
        (json!(4), json!(3))
    );
    assert_eq!(w1["counted_label"], "3 or 4 counted");
    assert_eq!(w1["verdict"], "uncertain");
    let w2 = row(&p, "Washer 2");
    assert_eq!(w2["counted_label"], "1 to 3 counted");
    assert_eq!(w2["verdict"], "uncertain");
    let d1 = row(&p, "Dryer 1");
    assert_eq!(
        (d1["verdict"].clone(), d1["by"].clone()),
        (json!("more_counted"), json!(1))
    );
}

#[laravel::test]
async fn f004_as2_6_no_meter_disabled_meter_and_unvalidated_profile(app: Application) {
    let k = kit(&app).await;
    k.unassign(&k.washer1, "07:00").await;
    k.disable(&k.meters[1], "07:00").await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.sell(&s, &k.washer2, 1, "08:10").await;
    k.sell(&s, &k.dryer1, 1, "08:10").await;
    k.cycle_marked(&k.dryer1, "08:20", "09:00", &[Mark::NotValidated])
        .await;
    let s = k.close(&s, "14:00").await;

    let p = page(&app, &k, &s).await;
    let w1 = row(&p, "Washer 1");
    assert_eq!(
        (w1["verdict"].clone(), w1["by"].clone(), w1["sold"].clone()),
        (json!("not_metered"), Value::Null, json!(1))
    );
    assert_eq!(w1["causes_label"], "no meter fitted");
    let w2 = row(&p, "Washer 2");
    assert_eq!(w2["verdict"], "not_metered");
    assert_eq!(w2["causes_label"], "meter disabled for the whole period");
    let d1 = row(&p, "Dryer 1");
    assert_eq!(d1["verdict"], "not_validated");
    assert_eq!(d1["sold"], 1);
}

#[laravel::test]
async fn a_machine_on_a_general_profile_is_not_validated(app: Application) {
    let k = kit(&app).await;
    let (id, general) = (
        k.dryer1.id,
        app::models::ApplianceProfile::shipped_id("general-dryer", 1),
    );
    db::query!("UPDATE machines SET profile_id = {general} WHERE id = {id}")
        .update()
        .await
        .unwrap();
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.dryer1, 1, "08:10").await;
    let s = k.close(&s, "14:00").await;

    let d1 = row(&page(&app, &k, &s).await, "Dryer 1");
    assert_eq!(d1["verdict"], "not_validated");
    assert_eq!(
        d1["causes_label"],
        "general profile, not checked on this machine"
    );
}

#[laravel::test]
async fn f004_as2_7_unrecognised_activity_is_noted_not_counted(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 1, "08:10").await;
    k.cycle(&k.washer1, "08:20", "09:20").await;
    k.unrecognised(&k.washer1, "10:00", "10:05").await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(
        (w1["counted"].clone(), w1["unrecognised"].clone()),
        (json!(1), json!(1))
    );
    assert_eq!(w1["unrecognised_ms"], json!([k.at("10:00")]));
    assert_eq!(w1["verdict"], "matches");
}

#[laravel::test]
async fn a_machine_moved_mid_shift_counts_both_meters_over_their_own_time(app: Application) {
    let k = kit(&app).await;
    let new_meter = Meter::factory()
        .with_channels(1)
        .recycle(&k.p.shop)
        .create()
        .await
        .unwrap();
    let s = k.shift(&k.p.ana, "08:00").await;
    k.sell(&s, &k.washer1, 2, "08:10").await;
    k.cycle(&k.washer1, "09:00", "10:00").await;
    k.move_to(&k.washer1, &new_meter, "11:00").await;
    k.cycle(&k.washer1, "12:00", "13:00").await;
    k.gap(
        &k.meters[0],
        "12:00",
        Some("13:00"),
        GapCause::MeterUnreachable,
    )
    .await;
    let s = k.close(&s, "14:00").await;

    let w1 = row(&page(&app, &k, &s).await, "Washer 1");
    assert_eq!(w1["counted"], 2);
    assert_eq!(w1["at_least"], false);
    assert!(stretches(&w1).is_empty(), "{w1}");
    assert_eq!(w1["verdict"], "matches");
}

#[laravel::test]
async fn an_open_gap_runs_to_now_on_an_open_shift(app: Application) {
    let k = kit(&app).await;
    let s = k.shift(&k.p.ana, "08:00").await;
    k.gap(&k.meters[0], "10:00", None, GapCause::MeterUnreachable)
        .await;

    let p = page(&app, &k, &s).await;
    assert_eq!(p.prop("open"), Some(&json!(true)));
    let gap = &stretches(&row(&p, "Washer 1"))[0];
    assert_eq!(
        (
            gap["from_ms"].clone(),
            gap["to_ms"].clone(),
            gap["open"].clone()
        ),
        (json!(k.at("10:00")), json!(k.at("20:00")), json!(true))
    );
}
