//! 027 US2: selling a service takes what it uses.

use crate::f027_common;

use f027_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f027_as2_1_the_amount_times_the_quantity_leaves_the_stock(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(2)]).await;
    assert_eq!(moved(&s.ariel).await, [used(2, "Wash")]);
    assert_eq!(on_hand(&s.ariel).await, 22);
    assert_eq!(sale["on_hand"][s.ariel.id.to_string()], 22);
    let named = one("SELECT sale_id FROM stock_entries WHERE type = 'used'").await;
    assert_eq!(sale["id"], json!(named));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_as2_1_two_lines_of_one_item_are_one_entry(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(2), s.a_wash(1)]).await;
    assert_eq!(moved(&s.ariel).await, [used(3, "Wash")]);
}

#[laravel::test]
async fn f027_as2_2_the_amount_of_the_variant_sold_leaves_the_stock(app: Application) {
    let s = store(&app).await;
    let [basic, _, premium] = s.with_types(&app).await;
    let uses = json!([amounts(&s.cleaner, vec![20, 30, 40])]);
    f025::assert_saved(&s.put_uses(&app, &basic, uses).await);
    s.sells(&app, &[line(&premium, 2, 40_000, &[])]).await;
    let by = [used(80, "Shoe Cleaning, Premium")];
    assert_eq!(moved(&s.cleaner).await, by);
}

#[laravel::test]
async fn f027_as2_3_an_add_on_uses_as_if_it_was_sold_alone(app: Application) {
    let s = store(&app).await;
    let repel = json!({
        "name": "Water Repellent", "kind": "service", "price": "50", "sold": "add_on",
        "uses": [uses(&s.repellent, 15)],
    });
    let repel = added(&app, &s.kit, repel).await;
    s.saved(&app, &s.shoes, json!({ "add_ons": [repel.id] }))
        .await;
    let mut shoes = line(&s.shoes, 3, 20_000, &[]);
    let with = |piece: i64| json!({ "piece": piece, "item_id": repel.id, "quantity": 1, "shown_minor": 5_000 });
    shoes["add_ons"] = json!([with(1), with(3)]);
    s.sells(&app, &[shoes]).await;
    assert_eq!(moved(&s.repellent).await, [used(30, "Water Repellent")]);
}

#[laravel::test]
async fn f027_as2_3_a_service_picked_in_a_choice_uses_too(app: Application) {
    let s = store(&app).await;
    let hot = json!({
        "name": "Hot wash", "kind": "washer", "price": "80", "uses": [uses(&s.ariel, 2)],
    });
    let hot = added(&app, &s.kit, hot).await;
    let extra = json!({
        "name": "Fold", "kind": "service", "price": "30", "uses": [uses(&s.surf, 1)],
    });
    let extra = added(&app, &s.kit, extra).await;
    let parts = vec![part(&hot, 1), choice("Extra", 1, &[&extra, &s.shoes])];
    let day = package(&s.kit, "Day", 20_000, parts).await;
    let picked = |pick| line(&day, 1, 20_000, &[holds(&hot, 1), holds(pick, 1)]);
    s.sells(&app, &[picked(&extra)]).await;
    s.sells(&app, &[picked(&s.shoes)]).await;
    assert_eq!(moved(&s.surf).await, [used(1, "Fold")]);
    let twice = [used(2, "Hot wash"), used(2, "Hot wash")];
    assert_eq!(moved(&s.ariel).await, twice);
}

#[laravel::test]
async fn f027_as2_4_an_approved_void_puts_it_back(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(2), s.ariel_alone(3)]).await;
    s.void(&app, &sale, "approve").await;
    assert_eq!(on_hand(&s.ariel).await, 24);
    let moved = moved(&s.ariel).await;
    assert!(moved.contains(&put_back(2)) && moved.contains(&put_back(3)));
    // Each names the entry that it puts back.
    let paired = one("SELECT CAST(count(*) AS TEXT) FROM stock_entries b
         JOIN stock_entries o ON o.id = b.puts_back_id
         WHERE b.type = 'voided_back' AND b.delta = -o.delta AND b.void_decision_id IS NOT NULL")
    .await;
    assert_eq!(paired, "2");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_as2_4_a_rejected_void_moves_nothing(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let sale = s.sells(&app, &[s.a_wash(2)]).await;
    s.void(&app, &sale, "reject").await;
    assert_eq!(moved(&s.ariel).await, [used(2, "Wash")]);
}

#[laravel::test]
async fn f027_as2_5_sold_and_used_are_two_entries(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(1), s.ariel_alone(2)]).await;
    let moved = moved(&s.ariel).await;
    assert_eq!(moved.len(), 2, "{moved:?}");
    assert!(moved.contains(&sold(2)) && moved.contains(&used(1, "Wash")));
}

#[laravel::test]
async fn f027_as2_8_below_zero_until_a_delivery_or_a_count(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.stock(&app, "count", &s.ariel, 1).await;
    s.sells(&app, &[s.a_wash(3)]).await;
    assert_eq!(on_hand(&s.ariel).await, -2);
    let list = owner_page(&app, &s.kit, "stock").await.assert_inertia();
    let rows = list.prop("rows").unwrap().as_array().unwrap();
    let of = |id| rows.iter().find(|r| r["item"]["id"] == json!(id)).unwrap();
    assert_eq!(of(s.ariel.id)["item"]["below_zero"], true);

    // It cannot be sold on its own, and the wash can.
    s.cannot_sell(&app, &[s.ariel_alone(1)], "out_of_stock")
        .await;
    s.sells(&app, &[s.a_wash(1)]).await;
    s.stock(&app, "stock_in", &s.ariel, 4).await;
    assert_eq!(on_hand(&s.ariel).await, 1);
    s.sells(&app, &[s.ariel_alone(1)]).await;
}

#[laravel::test]
async fn f027_as2_9_only_what_is_sold_is_refused(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.stock(&app, "count", &s.ariel, 1).await;
    let two = [s.a_wash(1), s.ariel_alone(2)];
    let said = s.cannot_sell(&app, &two, "out_of_stock").await;
    assert_eq!(
        said["errors"]["lines.1.item_id"],
        json!(["Only 1 Ariel left."])
    );
    assert_eq!(on_hand(&s.ariel).await, 1);
    s.sells(&app, &[s.a_wash(1), s.ariel_alone(1)]).await;
    assert_eq!(on_hand(&s.ariel).await, -1);
}

/// SC-002 over a dealt mix: units on hand are what came in, less what left, plus what voids put
/// back, from the last count on.
#[laravel::test]
async fn f027_sc002_units_on_hand_add_up(app: Application) {
    let s = store_now(&app).await;
    s.wash_uses_ariel(&app).await;
    let mut units = 24;
    let mut deal: u64 = 27;
    let mut dealt = |sides: u64| {
        // The generator of `java.util.Random`: the same mix every time.
        deal = (deal.wrapping_mul(0x5_DEEC_E66D) + 0xB) & ((1 << 48) - 1);
        i64::try_from((deal >> 17) % sides).unwrap()
    };
    for _ in 0..60 {
        let n = dealt(4) + 1;
        match dealt(6) {
            0 => {
                s.stock(&app, "stock_in", &s.ariel, n * 3).await;
                units += n * 3;
            }
            1 if units >= n => {
                s.stock(&app, "write_off", &s.ariel, n).await;
                units -= n;
            }
            2 => {
                s.stock(&app, "count", &s.ariel, n * 5).await;
                units = n * 5;
            }
            3 => {
                let sale = s.sells(&app, &[s.a_wash(n)]).await;
                s.void(&app, &sale, "approve").await;
            }
            4 if units > 0 => {
                s.sells(&app, &[s.a_wash(n), s.ariel_alone(1)]).await;
                units -= n + 1;
            }
            _ => {
                s.sells(&app, &[s.a_wash(n)]).await;
                units -= n;
            }
        }
        assert_eq!(on_hand(&s.ariel).await, units);
    }
    assert_history_agrees().await;
}

/// What is added to an order is a sale of its own, with what it uses (024).
#[laravel::test]
async fn f027_an_extra_sale_on_an_order_uses_too(app: Application) {
    let s = store(&app).await;
    let repel = json!({
        "name": "Water Repellent", "kind": "service", "price": "50", "sold": "add_on",
        "uses": [uses(&s.repellent, 15)],
    });
    let repel = added(&app, &s.kit, repel).await;
    let offered = json!({ "add_ons": [repel.id], "tracked": true });
    s.saved(&app, &s.shoes, offered).await;
    let mut shoes = line(&s.shoes, 2, 20_000, &[]);
    shoes["tracked"] = json!(true);
    let first = s.sells(&app, &[shoes]).await;
    assert_eq!(moved(&s.repellent).await, []);

    let mut extra = s.sale(&[]);
    extra.as_object_mut().unwrap().remove("lines");
    extra["order"] = json!({ "id": order_of(&first).await });
    extra["add_ons"] = json!([{
        "line": 1, "piece": 2, "item_id": repel.id, "quantity": 1, "shown_minor": 5_000,
    }]);
    let extra = stored(&app, &s.ana.token, "sale", extra).await;
    assert_eq!(moved(&s.repellent).await, [used(15, "Water Repellent")]);
    s.void(&app, &extra, "approve").await;
    assert_eq!(on_hand(&s.repellent).await, 100);
    assert_history_agrees().await;
}

async fn order_of(sale: &Value) -> String {
    one(&format!(
        "SELECT id FROM orders WHERE sale_id = {}",
        sale["id"].to_string().replace('"', "'")
    ))
    .await
}
