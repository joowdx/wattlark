//! 011 AS2-3 to AS2-5: the owner's sales are in the machine check, by their shift or by time, and
//! what no shift owns is decided on its own (research R5).

use crate::f003_common;
use crate::f004_common;

use app::models::{GapCause, Machine, Sale, Shift};
use f003_common::queue::put_in;
use f003_common::{count, sale_form, submit_key};
use f004_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The owner sells one wash on `m` at the counter at `at`, with `shift` open or none.
async fn owner_sells(
    app: &Application,
    k: &Kit,
    shift: Option<&Shift>,
    m: &Machine,
    at: &str,
) -> Sale {
    k.set_clock(at);
    let line = k.p.line(&k.p.wash, 1).await;
    let key = submit_key(app, &k.p.owner, &k.p).await;
    let mut form = sale_form(&key, None, &[line]);
    let shown = shift.map(|s| s.id.to_string()).unwrap_or_default();
    form.push(("shift_id".to_owned(), shown));
    let before = count("sales").await;
    app.post(k.p.path("/sales"))
        .acting_as(&k.p.owner)
        .from(&k.p.counter())
        .form(form)
        .await;
    assert_eq!(count("sales").await, before + 1);
    let sale = Sale::query()
        .filter(Sale::submit_key.eq(key))
        .first()
        .await
        .unwrap()
        .expect("the sale is stored");
    put_in(&sale, m.id, sale.ts_ms).await;
    k.set_clock("20:00");
    sale
}

async fn days(app: &Application, k: &Kit, query: &str) -> AssertablePage {
    let url = format!("/shops/{}/reconciliations?{query}", k.p.shop.id);
    k.page(app, &url).await
}

async fn today(app: &Application, k: &Kit) -> AssertablePage {
    days(app, k, &format!("from={DAY}&to={DAY}")).await
}

fn no_shift(page: &AssertablePage) -> Vec<Value> {
    page.prop("no_shift")
        .and_then(Value::as_array)
        .cloned()
        .expect("no_shift")
}

/// Name, sold, counted and verdict of `row`.
fn figures(row: &Value) -> (&str, i64, i64, &str) {
    (
        row["machine"]["name"].as_str().expect("a machine row"),
        row["sold"].as_i64().unwrap(),
        row["counted"].as_i64().unwrap(),
        row["verdict"].as_str().unwrap(),
    )
}

#[laravel::test]
async fn f011_as2_3_a_wash_with_no_shift_open_matches_its_cycle(app: Application) {
    let k = kit(&app).await;
    owner_sells(&app, &k, None, &k.washer2, "08:00").await;
    k.cycle(&k.washer2, "08:05", "09:05").await;
    let shift = k.shift(&k.p.ana, "10:00").await;
    k.sell(&shift, &k.washer2, 1, "10:05").await;
    k.cycle(&k.washer2, "10:10", "11:10").await;
    k.close(&shift, "12:00").await;

    let page = today(&app, &k).await;
    let apart = no_shift(&page);
    assert_eq!(apart.len(), 1, "{apart:?}");
    assert_eq!(figures(&apart[0]), ("Washer 2", 1, 1, "matches"));
    assert_eq!(apart[0]["verdict_label"], "Matches");
    assert_eq!(
        figures(&row(&page, "Washer 2")),
        ("Washer 2", 1, 1, "matches")
    );
    let totals = page.prop("totals").unwrap();
    assert_eq!(
        (&totals["sold"], &totals["counted"]),
        (&json!(2), &json!(2))
    );

    let anas = days(&app, &k, &format!("attendant={}", k.p.ana.id)).await;
    assert!(no_shift(&anas).is_empty(), "no shift is no attendant's");
    let own = k.page(&app, &Kit::shift_url(&shift)).await;
    assert!(no_shift(&own).is_empty());
}

#[laravel::test]
async fn f011_as2_3_the_machines_day_marks_what_no_shift_owns(app: Application) {
    let k = kit(&app).await;
    owner_sells(&app, &k, None, &k.washer2, "08:00").await;
    k.cycle(&k.washer2, "08:05", "09:05").await;
    let shift = k.shift(&k.p.ana, "10:00").await;
    k.sell(&shift, &k.washer2, 1, "10:05").await;
    k.cycle(&k.washer2, "10:10", "11:10").await;

    let url = format!("/machines/{}/reconciliation", k.washer2.id);
    let page = k.page(&app, &format!("{url}?from={DAY}&to={DAY}")).await;
    let entries = page.prop("entries").unwrap().as_array().unwrap().clone();
    let seen: Vec<_> = entries
        .iter()
        .map(|e| (e["kind"].as_str().unwrap(), e["no_shift"] == json!(true)))
        .collect();
    assert_eq!(
        seen,
        [
            ("put_in", true),
            ("cycle", true),
            ("put_in", false),
            ("cycle", false)
        ]
    );
    assert_eq!(entries[0]["attendant"], "owner");
    assert_eq!(
        figures(page.prop("no_shift").unwrap()),
        ("Washer 2", 1, 1, "matches")
    );
    let of_shift = k.page(&app, &format!("{url}?shift={}", shift.id)).await;
    assert_eq!(of_shift.prop("no_shift"), Some(&Value::Null));
    of_shift.has_count("entries", 2);
}

#[laravel::test]
async fn f011_as2_4_the_owners_wash_in_a_shift_counts_there(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    let sale = owner_sells(&app, &k, Some(&shift), &k.washer2, "08:10").await;
    assert_eq!(sale.shift_id, Some(shift.id));
    k.cycle(&k.washer2, "08:15", "09:15").await;
    for page in [
        k.page(&app, &Kit::shift_url(&shift)).await,
        today(&app, &k).await,
    ] {
        assert_eq!(
            figures(&row(&page, "Washer 2")),
            ("Washer 2", 1, 1, "matches")
        );
        assert!(no_shift(&page).is_empty());
    }
}

#[laravel::test]
async fn f011_as2_5_just_after_a_close_both_count_with_that_shift(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    k.close(&shift, "17:00").await;
    let shift_page = format!("/shifts/{}", shift.id);
    let before = k.page(&app, &shift_page).await;

    let sale = owner_sells(&app, &k, None, &k.washer2, "17:05").await;
    assert_eq!(sale.shift_id, None);
    k.cycle(&k.washer2, "17:07", "18:07").await;
    for page in [
        k.page(&app, &Kit::shift_url(&shift)).await,
        today(&app, &k).await,
    ] {
        let washer = row(&page, "Washer 2");
        assert_eq!(figures(&washer), ("Washer 2", 1, 1, "matches"));
        assert_eq!(washer["in_grace"], 1);
        assert!(no_shift(&page).is_empty());
    }
    let after = k.page(&app, &shift_page).await;
    assert_eq!(
        before.prop("shift"),
        after.prop("shift"),
        "the closed cash figures stay"
    );
}

/// The grace window is 004's: its last millisecond is in, the next is not.
#[laravel::test]
async fn f011_as2_5_the_grace_window_ends_for_a_sale_as_for_a_cycle(app: Application) {
    let k = kit(&app).await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    k.close(&shift, "17:00").await;
    owner_sells(&app, &k, None, &k.washer1, "17:15").await;
    k.cycle(&k.washer1, "17:15", "18:00").await;
    owner_sells(&app, &k, None, &k.washer2, "17:16").await;
    k.cycle(&k.washer2, "17:16", "18:00").await;

    let own = k.page(&app, &Kit::shift_url(&shift)).await;
    let page = today(&app, &k).await;
    for p in [&own, &page] {
        assert_eq!(figures(&row(p, "Washer 1")), ("Washer 1", 1, 1, "matches"));
        assert_eq!(figures(&row(p, "Washer 2")), ("Washer 2", 0, 0, "matches"));
    }
    let apart = no_shift(&page);
    assert_eq!(apart.len(), 1, "{apart:?}");
    assert_eq!(figures(&apart[0]), ("Washer 2", 1, 1, "matches"));
}

/// The known limit of research R5: sold just before a shift opens, started just after.
#[laravel::test]
async fn f011_fr008_a_wash_across_an_opening_shows_as_a_pair(app: Application) {
    let k = kit(&app).await;
    owner_sells(&app, &k, None, &k.washer1, "07:58").await;
    k.shift(&k.p.ana, "08:00").await;
    k.cycle(&k.washer1, "08:01", "09:01").await;

    let page = today(&app, &k).await;
    assert_eq!(
        figures(&row(&page, "Washer 1")),
        ("Washer 1", 0, 1, "more_counted")
    );
    let apart = no_shift(&page);
    assert_eq!(apart.len(), 1, "{apart:?}");
    assert_eq!(figures(&apart[0]), ("Washer 1", 1, 0, "more_sold"));
    let totals = page.prop("totals").unwrap();
    assert_eq!(
        (&totals["sold"], &totals["counted"]),
        (&json!(1), &json!(1))
    );
}

/// With no start date the time before the shop's first record is no blind time.
#[laravel::test]
async fn f011_fr009_all_days_begin_at_the_shops_first_record(app: Application) {
    let k = kit(&app).await;
    owner_sells(&app, &k, None, &k.washer1, "07:00").await;
    k.cycle(&k.washer1, "07:05", "08:00").await;

    let page = days(&app, &k, &format!("to={DAY}")).await;
    let apart = no_shift(&page);
    assert_eq!(apart.len(), 1, "{apart:?}");
    assert_eq!(figures(&apart[0]), ("Washer 1", 1, 1, "matches"));
    assert_eq!(
        (&apart[0]["at_least"], &apart[0]["stretches"]),
        (&json!(false), &json!([]))
    );
}

/// What the meter could not see while no shift was open belongs to the no-shift row only.
#[laravel::test]
async fn f011_fr009_a_gap_with_no_shift_open_is_the_no_shift_rows(app: Application) {
    let k = kit(&app).await;
    owner_sells(&app, &k, None, &k.washer1, "07:00").await;
    let meter = k.meter_of(&k.washer1);
    k.gap(meter, "07:01", Some("07:31"), GapCause::MeterUnreachable)
        .await;
    let shift = k.shift(&k.p.ana, "08:00").await;
    k.sell(&shift, &k.washer1, 1, "08:05").await;
    k.cycle(&k.washer1, "08:10", "09:10").await;

    let page = today(&app, &k).await;
    assert_eq!(
        figures(&row(&page, "Washer 1")),
        ("Washer 1", 1, 1, "matches")
    );
    let apart = no_shift(&page);
    assert_eq!(figures(&apart[0]), ("Washer 1", 1, 0, "cannot_check"));
    assert_eq!(
        apart[0]["verdict_label"],
        "Cannot be checked: the meter could not see 30 min of the time with no shift open"
    );
}
