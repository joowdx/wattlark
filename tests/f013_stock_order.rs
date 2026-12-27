//! 013 research R14: units on hand and what a count missed follow the order things were made in, not
//! the order they arrived in. What a count stored on arrival stays as it was.

use crate::f013_common;

use app::actions::stock::{self, NewStock, NewStockLine, Submission};
use app::actions::{Made, void_requests};
use app::models::{Sale, StockEntry, StockType};
use f013_common::f010::Kit;
use f013_common::{
    MINUTE, SECOND_TOKEN, hour_of_two, opening, outcomes, outcomes_from, owner_sells, sachets,
    stock_in,
};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

fn count(kit: &Kit, units: i64) -> Value {
    json!({ "type": "count", "lines": [{ "item_id": kit.product.id, "counted": units }] })
}

async fn on_hand(kit: &Kit) -> i64 {
    let one = StockEntry::on_hand(kit.product.id).await.unwrap();
    let all = StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap();
    assert_eq!(all.get(&kit.product.id), Some(&one));
    one
}

async fn item_page(app: &Application, kit: &Kit) -> AssertablePage {
    app.get(format!("/items/{}/stock", kit.product.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
}

async fn list_page(app: &Application, kit: &Kit) -> AssertablePage {
    app.get(format!("/shops/{}/stock", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia()
}

async fn counts() -> Vec<StockEntry> {
    StockEntry::query()
        .filter(StockEntry::r#type.eq(StockType::Count))
        .order_by(StockEntry::ts_ms)
        .get()
        .await
        .unwrap()
}

#[laravel::test]
async fn f013_a_sale_made_before_a_count_changes_what_it_missed_not_the_units(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let counted = [ben.record(101, "stock", from + 5 * MINUTE, count(&kit, 22))];
    assert_eq!(
        outcomes_from(&app, SECOND_TOKEN, &counted).await,
        ["stored"]
    );
    item_page(&app, &kit)
        .await
        .equals("report.missing", 2)
        .equals("entries.0.variance", -2);

    let late = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
    ];
    assert_eq!(outcomes(&app, &late).await, ["stored", "stored"]);
    assert_eq!(on_hand(&kit).await, 22);
    // In the order made: the opening balance, the sale, the count; the newest first.
    item_page(&app, &kit)
        .await
        .equals("report.missing", 0)
        .equals("report.closing", 22)
        .equals("entries.0.entry.type", "count")
        .equals("entries.0.entry.delta", -2)
        .equals("entries.0.variance", 0)
        .equals("entries.1.entry.type", "sold")
        .equals("entries.1.variance", json!(null));
    list_page(&app, &kit)
        .await
        .equals("rows.0.missing", 0)
        .equals("rows.0.item.on_hand", 22);
}

#[laravel::test]
async fn f013_a_sale_made_after_a_count_takes_its_units(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let counted = [ben.record(101, "stock", from + 5 * MINUTE, count(&kit, 20))];
    assert_eq!(
        outcomes_from(&app, SECOND_TOKEN, &counted).await,
        ["stored"]
    );
    let late = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "stock", from + MINUTE, stock_in(&kit)),
        ana.record(3, "sale", from + 6 * MINUTE, sachets(&kit, 1)),
    ];
    assert_eq!(outcomes(&app, &late).await, ["stored", "stored", "stored"]);
    assert_eq!(on_hand(&kit).await, 18);
    item_page(&app, &kit).await.equals("report.missing", 9);
}

#[laravel::test]
async fn f013_a_reversed_count_is_skipped_and_the_next_one_compares_with_the_one_before(
    app: Application,
) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let two = [
        ben.record(101, "stock", from + 5 * MINUTE, count(&kit, 2)),
        ben.record(102, "stock", from + 6 * MINUTE, count(&kit, 21)),
    ];
    assert_eq!(
        outcomes_from(&app, SECOND_TOKEN, &two).await,
        ["stored", "stored"]
    );
    let late = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sachets(&kit, 1)),
    ];
    assert_eq!(outcomes(&app, &late).await, ["stored", "stored"]);
    item_page(&app, &kit)
        .await
        .equals("report.missing", 20)
        .equals("report.surplus", 19);

    let owner = &kit.pos.owner;
    let [mistyped, right] = counts().await.try_into().unwrap();
    stock::reverse(owner, &mistyped, "Typed wrong", &Made::now())
        .await
        .unwrap();
    assert_eq!(on_hand(&kit).await, 21);
    item_page(&app, &kit)
        .await
        .equals("report.missing", 1)
        .equals("report.surplus", 0)
        .equals("report.closing", 21);
    list_page(&app, &kit).await.equals("rows.0.missing", 1);

    stock::reverse(owner, &right, "Wrong shelf", &Made::now())
        .await
        .unwrap();
    assert_eq!(on_hand(&kit).await, 22);
    item_page(&app, &kit).await.equals("report.missing", 0);
}

#[laravel::test]
async fn f013_with_nothing_late_the_units_are_the_plain_sum(app: Application) {
    let (kit, _, _, _) = hour_of_two(&app, "ben").await;
    let owner = &kit.pos.owner;
    let enter = async |no: i64, kind: Submission, units: i64| {
        let counting = kind == Submission::Count;
        let new = NewStock {
            submit_key: format!("plain-sum-key-00{no}"),
            kind,
            lines: vec![NewStockLine {
                item_id: kit.product.id,
                quantity: (!counting).then_some(units),
                counted: counting.then_some(units),
                reason: None,
                note: None,
            }],
        };
        stock::record(owner, &kit.pos.shop, new, None, &Made::now())
            .await
            .unwrap()
    };
    let same = async || {
        let sum: i64 = StockEntry::query()
            .get()
            .await
            .unwrap()
            .iter()
            .map(|e| e.delta)
            .sum();
        assert_eq!(on_hand(&kit).await, sum);
        item_page(&app, &kit).await.equals("report.closing", sum);
    };
    enter(1, Submission::StockIn, 6).await;
    app.travel(1.minutes());
    owner_sells(&kit, None).await;
    app.travel(1.minutes());
    enter(2, Submission::Count, 27).await;
    same().await;
    app.travel(1.minutes());
    let sale = Sale::query().first_or_fail().await.unwrap();
    void_requests::request(owner, &sale, "Wrong item", None, &Made::now())
        .await
        .unwrap();
    app.travel(1.minutes());
    enter(3, Submission::Count, 30).await;
    same().await;
    let [_, last] = counts().await.try_into().unwrap();
    assert_eq!(last.delta, 2);
    app.travel(1.minutes());
    stock::reverse(owner, &last, "Typed wrong", &Made::now())
        .await
        .unwrap();
    same().await;
}

#[laravel::test]
async fn f010_as3_5_a_sale_made_without_the_server_may_take_units_below_zero(app: Application) {
    let (kit, ana, ben, from) = hour_of_two(&app, "ben").await;
    let counted = [ben.record(101, "stock", from + 5 * MINUTE, count(&kit, 1))];
    assert_eq!(
        outcomes_from(&app, SECOND_TOKEN, &counted).await,
        ["stored"]
    );
    let late = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + 6 * MINUTE, sachets(&kit, 1)),
    ];
    assert_eq!(outcomes(&app, &late).await, ["stored", "stored"]);
    assert_eq!(on_hand(&kit).await, -1);
    let page = list_page(&app, &kit).await;
    let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
    let named = |row: &&Value| row["item"]["id"] == json!(kit.product.id);
    let row = rows.iter().find(named).unwrap();
    assert_eq!(row["item"]["below_zero"], json!(true), "{row}");
}
