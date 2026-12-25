//! 018 US2: a package is sold as one line, with what the owner put in it and nothing else.

mod f018_common;

use app::actions::catalogue_items::ItemChanges;
use app::actions::package_parts::NewPart;
use app::models::{
    CatalogueItem, Machine, MachineKind, Order, OrderName, Sale, SaleLinePart, Shift, SoldItem,
    StockEntry,
};
use app::support::Money;
use f018_common::f014::f010::f003::queue::put_in;
use f018_common::f014::f010::f003::voids::{decide, latest_request, request_void};
use f018_common::f014::f010::f003::{self, count};
use f018_common::f014::f010::{kit, refused, sign_in, stored};
use f018_common::f014::{Kit, opening};
use f018_common::{
    ON_HAND, change, holds, in_cash, line, package, part, shelf, standard, standards,
};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The kit with Ana signed in and her shift open.
async fn counter(app: &Application) -> (Kit, String) {
    let kit = kit().await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    (kit, token)
}

async fn last_sale() -> Sale {
    f003::last_sale().await
}

async fn runs(sale: &Sale) -> [Vec<String>; 2] {
    let sold = SoldItem::of_sale(sale.id).await.unwrap();
    [MachineKind::Washer, MachineKind::Dryer].map(|kind| SoldItem::runs(&sold, kind))
}

async fn on_hand(kit: &Kit, item: &CatalogueItem) -> i64 {
    StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap()[&item.id]
}

/// What the Counter says when the owner sells `lines`: the errors of the page.
async fn on_the_counter(app: &Application, kit: &Kit, lines: &[Value]) -> Value {
    let p = &kit.pos;
    let shift = Shift::open_in(p.shop.id).await.unwrap();
    let page = app
        .post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .follow_redirects()
        .json(json!({
            "shift_id": shift.map(|s| s.id), "submit_key": laravel::str::random(32), "payment": "cash",
            "lines": lines,
        }))
        .header("accept", "text/html")
        .await
        .assert_inertia();
    page.prop("errors").cloned().unwrap_or_default()
}

#[laravel::test]
async fn f018_as2_4_folding_on_top_is_a_line_of_its_own(app: Application) {
    let (kit, token) = counter(&app).await;
    let (standard, folding) = (standard(&kit).await, shelf(&kit).await.folding);
    let lines = [standards(&kit, &standard, 1), line(&folding, 1, 3_000, &[])];
    stored(&app, &token, "sale", in_cash(&lines)).await;

    let sale = last_sale().await;
    assert_eq!(sale.total_minor, 16_000);
    let lines = sale.lines().await.unwrap();
    let lines: Vec<_> = lines
        .iter()
        .map(|l| (&*l.item_name, l.line_total_minor))
        .collect();
    assert_eq!(lines, [("Standard", 13_000), ("Folding", 3_000)]);
    assert_eq!(count("sale_line_parts").await, 2);
}

#[laravel::test]
async fn f018_as2_5_two_packages_make_one_order_of_two_washes_and_two_dries(app: Application) {
    let (kit, token) = counter(&app).await;
    let standard = standard(&kit).await;
    stored(
        &app,
        &token,
        "sale",
        in_cash(&[standards(&kit, &standard, 2)]),
    )
    .await;

    let sale = last_sale().await;
    assert_eq!(sale.total_minor, 26_000);
    assert_eq!(count("orders").await, 1);
    let [washes, dries] = runs(&sale).await;
    assert_eq!(
        (washes, dries),
        (vec!["Wash".to_owned(); 2], vec!["Dry".to_owned(); 2])
    );

    let parts = SaleLinePart::query().order_by(SaleLinePart::part_no);
    let parts = parts.get().await.unwrap();
    let parts = parts.iter().map(|p| {
        (
            &*p.item_name,
            p.part_no,
            p.quantity,
            p.unit_price_minor,
            p.choice_name.as_deref(),
        )
    });
    let alone = [("Wash", 1, 1, 6_000, None), ("Dry", 2, 1, 5_000, None)];
    assert_eq!(parts.collect::<Vec<_>>(), alone);
}

#[laravel::test]
async fn f018_as2_6_the_wash_in_a_package_can_have_a_name_and_be_paid_later(app: Application) {
    let (kit, token) = counter(&app).await;
    let standard = standard(&kit).await;
    let mut sale = in_cash(&[standards(&kit, &standard, 1)]);
    sale["payment"] = json!("later");
    sale["name"] = json!("Mrs. Cruz");
    stored(&app, &token, "sale", sale).await;

    let order = Order::of_sale(last_sale().await.id).await.unwrap().unwrap();
    let name = OrderName::find(order.id).await.unwrap().map(|n| n.name);
    assert_eq!(name.as_deref(), Some("Mrs. Cruz"));
}

#[laravel::test]
async fn f018_as2_7_a_package_without_a_wash_or_dry_makes_no_order(app: Application) {
    let (kit, token) = counter(&app).await;
    let shelf = shelf(&kit).await;
    let extras = vec![part(&shelf.folding, 1), part(&shelf.ariel, 2)];
    let extras = package(&kit, "Extras", 5_000, extras).await;
    let parts = [holds(&shelf.folding, 1), holds(&shelf.ariel, 2)];
    let mut sale = in_cash(&[line(&extras, 3, 5_000, &parts)]);
    stored(&app, &token, "sale", sale.clone()).await;
    assert_eq!(count("orders").await, 0);
    assert_eq!(on_hand(&kit, &shelf.ariel).await, ON_HAND - 6);

    // Nothing comes back for it, so it is paid now.
    sale["payment"] = json!("later");
    refused(&app, &token, "sale", sale, "invalid").await;
    assert_eq!(count("sales").await, 1);
}

/// The loads of the only day there is, as the machine check counts what was sold.
async fn loads(app: &Application, kit: &Kit) -> i64 {
    let url = format!("/shops/{}/reconciliations", kit.pos.shop.id);
    let page = app.get(&url).acting_as(&kit.pos.owner).await;
    let page = page.assert_inertia();
    page.prop("totals.sold").and_then(Value::as_i64).unwrap()
}

#[laravel::test]
async fn f018_as2_8_runs_in_packages_count_as_runs_sold_alone(app: Application) {
    let (kit, token) = counter(&app).await;
    let standard = standard(&kit).await;
    let alone = [
        line(&kit.pos.wash, 2, 6_000, &[]),
        line(&kit.pos.dry, 2, 5_000, &[]),
    ];
    let mut read = Vec::new();
    for lines in [alone.to_vec(), vec![standards(&kit, &standard, 2)]] {
        let before = loads(&app, &kit).await;
        stored(&app, &token, "sale", in_cash(&lines)).await;
        let sale = last_sale().await;
        for machine in [&kit.pos.washer, &kit.pos.dryer] {
            put_in(&sale, machine.id, sale.ts_ms).await;
        }
        read.push((runs(&sale).await, loads(&app, &kit).await - before));
    }
    assert_eq!(read[0].1, 4);
    assert_eq!(read[0], read[1]);
}

#[laravel::test]
async fn f018_as2_9_a_void_puts_back_what_was_in_the_package(app: Application) {
    let (kit, token) = counter(&app).await;
    let shelf = shelf(&kit).await;
    let full = vec![part(&kit.pos.wash, 1), part(&shelf.ariel, 2)];
    let full = package(&kit, "Full", 9_000, full).await;
    let parts = [holds(&kit.pos.wash, 1), holds(&shelf.ariel, 2)];
    let lines = [
        line(&full, 2, 9_000, &parts),
        line(&shelf.ariel, 1, 1_500, &[]),
    ];
    stored(&app, &token, "sale", in_cash(&lines)).await;
    assert_eq!(on_hand(&kit, &shelf.ariel).await, ON_HAND - 5);

    let (p, sale) = (&kit.pos, last_sale().await);
    request_void(&app, &p.owner, p, &sale, "wrong package").await;
    decide(&app, p, &latest_request(&sale).await, "approve", "").await;
    assert_eq!(on_hand(&kit, &shelf.ariel).await, ON_HAND);
}

#[laravel::test]
async fn f018_as2_10_a_package_that_changed_is_checked_again(app: Application) {
    let (kit, token) = counter(&app).await;
    let folding = shelf(&kit).await.folding;
    let standard = standard(&kit).await;
    let old = standards(&kit, &standard, 1);
    let parts = [
        part(&kit.pos.wash, 1),
        part(&kit.pos.dry, 1),
        part(&folding, 1),
    ];
    let changes = ItemChanges {
        parts: Some(parts.to_vec()),
        ..ItemChanges::default()
    };
    change(&kit, &standard, changes).await;

    let changed = "What is in Standard changed. Check the sale again.";
    let answer = refused(
        &app,
        &token,
        "sale",
        in_cash(std::slice::from_ref(&old)),
        "price_changed",
    )
    .await;
    assert_eq!(answer["errors"]["lines.0.item_id"], json!([changed]));
    let errors = on_the_counter(&app, &kit, std::slice::from_ref(&old)).await;
    assert_eq!(errors["_code"], "price_changed");
    assert_eq!(errors["lines.0.item_id"], changed);

    let dearer = ItemChanges {
        price: Some(Money(15_000)),
        ..ItemChanges::default()
    };
    change(&kit, &standard, dearer).await;
    // A page shows one message of a field, so it says both.
    let both = format!("Price changed from ₱130.00 to ₱150.00. {changed}");
    let errors = on_the_counter(&app, &kit, &[old]).await;
    assert_eq!(errors["lines.0.item_id"], both);
    let parts = [
        holds(&kit.pos.wash, 1),
        holds(&kit.pos.dry, 1),
        holds(&folding, 1),
    ];
    let old_price = in_cash(&[line(&standard, 1, 13_000, &parts)]);
    let answer = refused(&app, &token, "sale", old_price, "price_changed").await;
    let changed = "Price changed from ₱130.00 to ₱150.00.";
    assert_eq!(answer["errors"]["lines.0.item_id"], json!([changed]));
    assert_eq!(count("sales").await, 0);

    let new = in_cash(&[line(&standard, 1, 15_000, &parts)]);
    stored(&app, &token, "sale", new).await;
    assert_eq!(last_sale().await.total_minor, 15_000);
}

#[laravel::test]
async fn f018_a_dry_in_a_package_needs_a_dryer(app: Application) {
    let (kit, token) = counter(&app).await;
    let standard = standard(&kit).await;
    let dryers = Machine::query().filter(Machine::kind.eq(MachineKind::Dryer));
    update!(dryers { active: false }).await.unwrap();
    let sale = in_cash(&[standards(&kit, &standard, 1)]);
    let answer = refused(&app, &token, "sale", sale, "invalid").await;
    let message = answer["errors"]["lines.0.item_id"].to_string();
    assert!(message.contains("dryer"), "{answer}");
    assert_eq!(count("sales").await, 0);
}

#[laravel::test]
async fn f018_sc008_nothing_but_the_owners_package_can_be_sold(app: Application) {
    let (kit, token) = counter(&app).await;
    let shelf = shelf(&kit).await;
    let choice = NewPart {
        name: Some("Detergent".to_owned()),
        quantity: 1,
        items: vec![shelf.ariel.id, shelf.surf.id],
        usual: shelf.ariel.id,
    };
    let parts = vec![part(&kit.pos.wash, 2), part(&kit.pos.dry, 1), choice];
    let full = package(&kit, "Full", 18_000, parts).await;
    let standard = standard(&kit).await;
    let (wash, dry) = (holds(&kit.pos.wash, 2), holds(&kit.pos.dry, 1));
    let (ariel, surf) = (holds(&shelf.ariel, 1), holds(&shelf.surf, 1));
    let full_with = |parts: &[&Value]| {
        let parts: Vec<Value> = parts.iter().copied().cloned().collect();
        line(&full, 1, 18_000, &parts)
    };

    let changed = [
        ("a part less", full_with(&[&wash, &dry])),
        ("a part more", full_with(&[&wash, &dry, &ariel, &surf])),
        ("another order", full_with(&[&dry, &wash, &ariel])),
        (
            "one wash of two",
            full_with(&[&holds(&kit.pos.wash, 1), &dry, &ariel]),
        ),
        (
            "another wash",
            full_with(&[&holds(&shelf.hot_wash, 2), &dry, &ariel]),
        ),
        (
            "not in the choice",
            full_with(&[&wash, &dry, &holds(&shelf.tide, 1)]),
        ),
        (
            "two of the choice",
            full_with(&[&wash, &dry, &holds(&shelf.ariel, 2)]),
        ),
        (
            "a package in it",
            full_with(&[&wash, &dry, &holds(&standard, 1)]),
        ),
        (
            "another price",
            line(
                &full,
                1,
                17_000,
                &[wash.clone(), dry.clone(), ariel.clone()],
            ),
        ),
    ];
    let invalid = [
        (
            "no parts",
            line(&full, 1, 18_000, &[]),
            "Say what is in Full.",
        ),
        (
            "parts in a wash",
            line(&kit.pos.wash, 1, 6_000, &[holds(&kit.pos.dry, 1)]),
            "Only a package has other items in it.",
        ),
    ];
    for (name, line) in changed {
        refused(
            &app,
            &token,
            "sale",
            in_cash(std::slice::from_ref(&line)),
            "price_changed",
        )
        .await;
        let errors = on_the_counter(&app, &kit, &[line]).await;
        assert_eq!(errors["_code"], "price_changed", "{name}: {errors}");
    }
    for (name, line, message) in invalid {
        let sale = in_cash(std::slice::from_ref(&line));
        let answer = refused(&app, &token, "sale", sale, "invalid").await;
        assert_eq!(
            answer["errors"]["lines.0.parts"],
            json!([message]),
            "{name}"
        );
        let errors = on_the_counter(&app, &kit, &[line]).await;
        assert_eq!(errors["lines.0.parts"], message, "{name}");
    }
    assert_eq!(
        (count("sales").await, count("sale_line_parts").await),
        (0, 0)
    );

    for pick in [ariel, surf] {
        let sale = in_cash(&[full_with(&[&wash, &dry, &pick])]);
        stored(&app, &token, "sale", sale).await;
    }
    let errors = on_the_counter(&app, &kit, &[standards(&kit, &standard, 1)]).await;
    assert_eq!((errors, count("sales").await), (json!({}), 3));
}
