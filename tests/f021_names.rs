//! 021 US3 over `POST /records`: the name on the bag by what the tablet asked for when it sold,
//! whatever the owner has set since.

use crate::f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::models::{Asks, Order, SaleLine, SaleLinePart, SaleName};
use f021_common::asking;
use f021_common::f018::f014::f010::f003::{count, last_sale};
use f021_common::f018::f014::*;
use f021_common::f018::*;
use f021_common::shoes::shoes;
use laravel::testing::prelude::*;
use serde_json::json;

/// The name kept for the sale made last.
async fn kept() -> Option<String> {
    let named = SaleName::find(last_sale().await.id).await.unwrap();
    named.map(|n| n.name)
}

#[laravel::test]
async fn f021_as3_1_a_required_name_must_be_there(app: Application) {
    let f = shoes(&app).await;
    for name in [None, Some("   ")] {
        let answer = f
            .answer(&app, &f.sale(2, &[f.shoes("no", "required")], name))
            .await;
        assert_eq!(answer["result"], "refused", "{answer}");
        assert_eq!(answer["body"]["code"], "name_needed", "{answer}");
        assert!(answer["body"]["errors"]["name"].is_array(), "{answer}");
    }
    assert_eq!(count("sales").await, 0);

    let answer = f
        .answer(
            &app,
            &f.sale(2, &[f.shoes("no", "required")], Some(" Ana ")),
        )
        .await;
    assert_eq!(answer["result"], "stored", "{answer}");
    assert_eq!(kept().await.as_deref(), Some("Ana"));
}

#[laravel::test]
async fn f021_as3_1_a_sale_that_waited_without_its_name_is_held(app: Application) {
    let f = shoes(&app).await;
    let sent = [f.sale(2, &[f.shoes("no", "required")], None)];
    assert_eq!(outcomes(&app, &sent).await, ["cannot_store"]);
    assert_eq!(count("sales").await, 0);

    // The owner takes it as it is.
    f.decide(&app, 2, "accept").await;
    assert_eq!(count("sales").await, 1);
    assert_eq!(kept().await, None);
}

/// Held for its price, its name is told as a second reason, and the owner can take it without.
#[laravel::test]
async fn f021_as3_1_a_sale_held_for_something_else_can_be_taken_without_its_name(app: Application) {
    let f = shoes(&app).await;
    let cheap = asking(
        line(&f.sells.shoes, 1, 1_000, &[]),
        "required",
        "required",
        false,
    );
    assert_eq!(
        outcomes(&app, &[f.sale(2, &[cheap], None)]).await,
        ["unknown_price"]
    );
    f.decide(&app, 2, "accept").await;
    assert_eq!(count("sales").await, 0, "told first");

    f.decide(&app, 2, "accept_anyway").await;
    assert_eq!(count("sales").await, 1);
    assert_eq!(kept().await, None);
}

#[laravel::test]
async fn f021_as3_2_an_optional_name_may_be_empty(app: Application) {
    let f = shoes(&app).await;
    let sent = [
        f.sale(2, &[f.shoes("no", "optional")], None),
        f.sale(3, &[f.shoes("no", "optional")], Some("  ")),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 2]);
    assert_eq!(count("sale_names").await, 0);
}

#[laravel::test]
async fn f021_as3_3_a_name_nobody_asked_for_is_not_needed_and_is_kept(app: Application) {
    let f = shoes(&app).await;
    let without = f.sale(2, &[f.shoes("no", "no")], None);
    assert_eq!(outcomes(&app, &[without]).await, ["stored"]);
    assert_eq!(kept().await, None);

    let with = f.sale(3, &[f.shoes("no", "no")], Some("Ana"));
    assert_eq!(outcomes(&app, &[with]).await, ["stored"]);
    assert_eq!(kept().await.as_deref(), Some("Ana"));
    let order = Order::of_sale(last_sale().await.id).await.unwrap();
    assert!(order.is_none(), "it makes no order");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_as3_4_the_strictest_line_or_part_decides(app: Application) {
    let f = shoes(&app).await;
    let ironing = |name| {
        let line = line(&f.sells.ironing, 1, 5_000, &[]);
        asking(line, "no", name, false)
    };
    let without = [
        f.sale(2, &[ironing("optional"), f.shoes("no", "required")], None),
        f.sale(3, &[ironing("no"), f.pair("no", "required")], None),
        f.sale(4, &[ironing("no"), f.pair("no", "optional")], None),
    ];
    let outcomes = outcomes(&app, &without).await;
    assert_eq!(outcomes, ["cannot_store", "cannot_store", "stored"]);
}

#[laravel::test]
async fn f021_fr020_a_sale_is_judged_by_what_the_tablet_asked_for(app: Application) {
    let f = shoes(&app).await;
    let asked = AskedChanges {
        name: Some(Asks::Required),
        tracked: Some(true),
        ..AskedChanges::default()
    };
    let changes = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    change(&f.kit, &f.sells.shoes, changes).await;

    // Sold by settings from before, and one that says nothing of them.
    let silent = line(&f.sells.shoes, 1, 25_000, &[]);
    let sent = [
        f.sale(2, &[f.shoes("no", "no")], None),
        f.sale(3, &[silent], None),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 2]);
    let lines = SaleLine::query().get().await.unwrap();
    assert!(lines.iter().all(|line| !line.tracked));
}

#[laravel::test]
async fn f021_fr020_the_sale_keeps_what_was_tracked(app: Application) {
    let f = shoes(&app).await;
    let mut pair = f.pair("no", "no");
    pair["parts"][0]["tracked"] = json!(true);
    let mut sale = f.sale(2, &[pair], None);
    sale["data"]["order_number"] = json!(1);
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);

    let sale = last_sale().await;
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
    let lines = lines.get().await.unwrap();
    assert!(!lines[0].tracked, "the parts of a package have it");
    let parts = SaleLinePart::of(&lines).await.unwrap();
    assert_eq!(
        parts.iter().map(|p| p.tracked).collect::<Vec<_>>(),
        [true, false]
    );
    assert_history_agrees().await;
}

#[laravel::test]
async fn f021_fr003_only_a_service_is_tracked(app: Application) {
    let f = shoes(&app).await;
    let wash = asking(line(&f.kit.pos.wash, 1, 6_000, &[]), "no", "optional", true);
    let sachet = line(&f.kit.product, 1, 1_500, &[]);
    let package = asking(f.pair("no", "no"), "no", "required", false);
    for (no, bad) in [wash, asking(sachet, "no", "optional", false), package]
        .into_iter()
        .enumerate()
    {
        let mut sale = f.sale(2, &[bad], Some("Ana"));
        if no == 0 {
            sale["data"]["order_number"] = json!(1);
        }
        let answer = f.answer(&app, &sale).await;
        assert_eq!(answer["result"], "refused", "{answer}");
        assert_eq!(answer["body"]["code"], "invalid", "{answer}");
    }
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f021_fr020_an_app_from_before_the_settings_must_update(app: Application) {
    let f = shoes(&app).await;
    let response = app
        .post("/api/attendant/v1/records")
        .header("x-wattlark-app", "7")
        .token(&f.ana.token)
        .json(json!({ "attended": false, "records": [] }))
        .await;
    response.assert_status(426);
    response.assert_json_path("code", json!("app_outdated"));
}
