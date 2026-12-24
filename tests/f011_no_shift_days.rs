//! 011 AS2-1, AS2-2 and AS2-6: the owner's sales are in the item totals and the stock, and those
//! made with no shift open have their own row on Shifts, one per day and owner.

mod f011_common;

use std::sync::Arc;

use app::models::{Sale, StockEntry, StockType, User};
use app::services::Clock;
use app::support::fake::ManualClock;
use f011_common::f010::f003::shifts::{at, set};
use f011_common::f010::f003::*;
use f011_common::f010::kit;
use f011_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DAY: &str = "2026-12-01";
const NEXT: &str = "2026-12-02";

/// The shop with its clock on `text`, shop-local.
async fn shop_at(app: &Application, text: &str) -> (Pos, ManualClock) {
    let p = pos().await;
    let clock = ManualClock::new(at(&p, text));
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
    (p, clock)
}

async fn owner_page(app: &Application, p: &Pos, url: &str) -> AssertablePage {
    app.get(url).acting_as(&p.owner).await.assert_inertia()
}

async fn shifts_page(app: &Application, p: &Pos, query: &str) -> AssertablePage {
    owner_page(app, p, &format!("{}?{query}", p.path("/shifts"))).await
}

fn no_shift(page: &AssertablePage) -> Vec<Value> {
    page.prop("no_shift")
        .and_then(Value::as_array)
        .cloned()
        .expect("no_shift")
}

fn minor(value: &Value) -> i64 {
    value["minor"].as_i64().expect("an amount")
}

async fn void_by_owner(app: &Application, p: &Pos, sale: &Sale) {
    app.post(format!("/sales/{}/void-requests", sale.id))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form([("reason", "wrong item")])
        .await
        .assert_redirect_to(p.counter());
}

#[laravel::test]
async fn f011_as2_1_item_totals_count_the_owners_sales(app: Application) {
    let (p, clock) = shop_at(&app, &format!("{DAY}T08:00")).await;
    owner_sells(&app, &p, None, None, &[p.line(&p.wash, 1).await]).await;
    set(&p, &clock, &format!("{DAY}T09:00"));
    let shift = open_shift(&app, &p.ana, &p).await;
    owner_sells(&app, &p, Some(&shift), None, &[p.line(&p.wash, 2).await]).await;
    set(&p, &clock, &format!("{NEXT}T00:01"));
    owner_sells(&app, &p, Some(&shift), None, &[p.line(&p.wash, 4).await]).await;

    let washes = |page: AssertablePage| {
        let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
        rows.iter()
            .find(|r| r["name"] == "Wash")
            .map(|r| r["quantity"].as_i64().unwrap())
    };
    for (from, to, expected) in [(DAY, DAY, 3), (NEXT, NEXT, 4), (DAY, NEXT, 7)] {
        let url = p.path(&format!("/item-sales?from={from}&to={to}"));
        let page = owner_page(&app, &p, &url).await;
        assert_eq!(washes(page), Some(expected), "{from} to {to}");
    }
}

#[laravel::test]
async fn f011_as2_2_a_no_shift_sale_moves_the_stock(app: Application) {
    let k = kit().await;
    let lines = [k.pos.line(&k.product, 2).await];
    let sale = owner_sells(&app, &k.pos, None, None, &lines).await;
    assert_eq!(sale.shift_id, None);
    assert_eq!(StockEntry::on_hand(k.product.id).await.unwrap(), 22);
    let sold = StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::Sold))
        .first()
        .await
        .unwrap()
        .expect("a sold entry");
    assert_eq!((sold.delta, sold.sale_id), (-2, Some(sale.id)));

    void_by_owner(&app, &k.pos, &sale).await;
    assert_eq!(StockEntry::on_hand(k.product.id).await.unwrap(), 24);
}

#[laravel::test]
async fn f011_as2_6_the_days_no_shift_sales_have_one_row(app: Application) {
    let (p, clock) = shop_at(&app, &format!("{DAY}T08:00")).await;
    owner_sells(&app, &p, None, None, &ninety_five(&p).await).await;
    set(&p, &clock, &format!("{DAY}T08:10"));
    owner_sells(
        &app,
        &p,
        None,
        Some("GC20261201"),
        &[p.line(&p.wash, 1).await],
    )
    .await;
    set(&p, &clock, &format!("{DAY}T08:20"));
    let wrong = owner_sells(&app, &p, None, None, &[p.line(&p.dry, 1).await]).await;
    void_by_owner(&app, &p, &wrong).await;
    set(&p, &clock, &format!("{DAY}T09:00"));
    let shift = open_shift(&app, &p.ana, &p).await;
    owner_sells(&app, &p, Some(&shift), None, &[p.line(&p.dry, 1).await]).await;

    let page = shifts_page(&app, &p, &format!("from={DAY}&to={DAY}")).await;
    page.has_count("shifts", 1);
    let rows = no_shift(&page);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    assert_eq!(
        (&row["date"], &row["owner"], &row["sales"], &row["last_ms"]),
        (&json!(DAY), &json!("owner"), &json!(3), &json!(wrong.ts_ms))
    );
    assert_eq!(
        (
            minor(&row["cash"]),
            taken_by(&row["methods"], "GCash"),
            minor(&row["voided"])
        ),
        (9_500, 6_000, 5_000)
    );
    for absent in ["expected", "counted", "difference", "float"] {
        assert!(row.get(absent).is_none(), "{absent}");
    }

    let totals = page.prop("totals").unwrap();
    assert_eq!(
        ["float", "cash", "voided", "expected"].map(|k| minor(&totals[k])),
        [50_000, 14_500, 5_000, 55_000],
        "the row's money is in the page's totals and in no shift's"
    );
    assert_eq!(taken_by(&totals["methods"], "GCash"), 6_000);
    assert!(totals["counted"].is_null() && totals["difference"].is_null());

    let choices = page.prop("attendants").unwrap().as_array().unwrap().clone();
    let names: Vec<_> = choices.iter().map(|a| a["username"].clone()).collect();
    assert_eq!(
        names,
        [json!("ana"), json!("ben")],
        "an owner has no shifts"
    );
    let anas = shifts_page(&app, &p, &format!("attendant={}", p.ana.id)).await;
    anas.has_count("shifts", 1);
    assert!(no_shift(&anas).is_empty());
    assert_eq!(minor(&anas.prop("totals").unwrap()["cash"]), 5_000);
}

#[laravel::test]
async fn f011_as2_6_the_row_opens_the_days_sales(app: Application) {
    let (p, clock) = shop_at(&app, &format!("{DAY}T08:00")).await;
    let first = owner_sells(&app, &p, None, None, &ninety_five(&p).await).await;
    set(&p, &clock, &format!("{DAY}T08:10"));
    let wrong = owner_sells(&app, &p, None, None, &[p.line(&p.dry, 1).await]).await;
    void_by_owner(&app, &p, &wrong).await;
    set(&p, &clock, &format!("{DAY}T09:00"));
    let shift = open_shift(&app, &p.ana, &p).await;
    owner_sells(&app, &p, Some(&shift), None, &[p.line(&p.dry, 1).await]).await;

    let url = p.path(&format!("/no-shift-sales/{DAY}"));
    let page = owner_page(&app, &p, &url).await;
    page.component("Shifts/NoShift")
        .equals("date", DAY)
        .equals("sold_by", "owner")
        .equals("cash.minor", 9_500)
        .equals("methods", json!([]))
        .equals("voided.minor", 5_000)
        .has_count("sales", 2)
        .equals("sales.0.id", first.id.to_string())
        .equals("sales.1.id", wrong.id.to_string())
        .equals("sales.0.can_request_void", true)
        .equals("sales.1.can_request_void", false);

    app.get(&url).acting_as(&p.ana).await.assert_status(403);
    for wrong in ["2026-13-01", "2026-02-30", "yesterday", "2026-12-1"] {
        app.get(p.path(&format!("/no-shift-sales/{wrong}")))
            .acting_as(&p.owner)
            .await
            .assert_status(404);
    }
    owner_page(&app, &p, &p.path(&format!("/no-shift-sales/{NEXT}")))
        .await
        .has_count("sales", 0);
}

/// 23:59 and 00:01 in the shop are one UTC day, and two of the shop's.
#[laravel::test]
async fn f011_as2_6_a_sale_near_midnight_is_on_the_shops_day(app: Application) {
    let (p, clock) = shop_at(&app, &format!("{DAY}T23:59")).await;
    let late = owner_sells(&app, &p, None, None, &[p.line(&p.wash, 1).await]).await;
    set(&p, &clock, &format!("{NEXT}T00:01"));
    let early = owner_sells(&app, &p, None, None, &[p.line(&p.wash, 1).await]).await;

    let page = shifts_page(&app, &p, "").await;
    let days: Vec<_> = no_shift(&page)
        .iter()
        .map(|r| (r["date"].clone(), r["sales"].clone()))
        .collect();
    assert_eq!(days, [(json!(NEXT), json!(1)), (json!(DAY), json!(1))]);
    for (day, sale) in [(DAY, &late), (NEXT, &early)] {
        let listed = shifts_page(&app, &p, &format!("from={day}&to={day}")).await;
        assert_eq!(no_shift(&listed)[0]["last_ms"], json!(sale.ts_ms), "{day}");
        owner_page(&app, &p, &p.path(&format!("/no-shift-sales/{day}")))
            .await
            .has_count("sales", 1)
            .equals("sales.0.id", sale.id.to_string());
    }
}

#[laravel::test]
async fn f011_as2_6_two_owners_have_a_row_each(app: Application) {
    let (p, clock) = shop_at(&app, &format!("{DAY}T08:00")).await;
    owner_sells(&app, &p, None, None, &[p.line(&p.wash, 1).await]).await;
    set(&p, &clock, &format!("{DAY}T08:10"));
    let partner = User::factory()
        .state(|u, _| u.username("partner"))
        .create()
        .await
        .unwrap();
    let theirs = Sale::factory()
        .recycle(&p.shop)
        .recycle(&partner)
        .no_shift()
        .state({
            let ts = at(&p, &format!("{DAY}T08:10"));
            move |s, _| s.ts_ms(ts).total_minor(700)
        })
        .create()
        .await
        .unwrap();

    let page = shifts_page(&app, &p, &format!("from={DAY}&to={DAY}")).await;
    let rows = no_shift(&page);
    let figures: Vec<_> = rows
        .iter()
        .map(|r| (r["owner"].clone(), minor(&r["cash"])))
        .collect();
    assert_eq!(figures, [(json!("partner"), 700), (json!("owner"), 6_000)]);

    let url = |owner: &Value| {
        let id = owner.as_str().expect("owner_id");
        p.path(&format!("/no-shift-sales/{DAY}?owner={id}"))
    };
    let one = owner_page(&app, &p, &url(&rows[0]["owner_id"])).await;
    one.equals("sold_by", "partner")
        .has_count("sales", 1)
        .equals("sales.0.id", theirs.id.to_string())
        .equals("cash.minor", 700);
    let both = owner_page(&app, &p, &p.path(&format!("/no-shift-sales/{DAY}"))).await;
    both.equals("sold_by", "owner, partner")
        .has_count("sales", 2)
        .equals("cash.minor", 6_700);
}
