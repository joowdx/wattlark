//! 018 US7: the queue names what each order was bought with, for the app and for the owner
//! (contracts/attendant-api.md, contracts/owner-web.md).

use crate::f018_common;

use app::actions::catalogue_items::{self, ItemChanges};
use app::models::CatalogueItem;
use app::support::now_ms;
use f018_common::f014::f010::api_get;
use f018_common::f014::*;
use f018_common::{Shelf, full, fulls, shelf};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Order 1 of two washes, a hot wash, a folding and two sachets of Ariel, none in a package.
async fn sold(app: &Application) -> (Kit, Signed, Shelf, i64) {
    let (kit, ana, from) = hour(app).await;
    let shelf = shelf(&kit).await;
    app.travel(30.minutes());
    // The items are 40 minutes younger than the hour.
    let from = from + 45 * MINUTE;
    let line = |item: &CatalogueItem, quantity: i64, shown: i64| json!({ "item_id": item.id, "quantity": quantity, "shown_minor": shown });
    let sale = json!({
        "shift": { "key": key(1) }, "payment": "cash", "order_number": 1,
        "lines": [
            line(&kit.pos.wash, 2, 6_000), line(&shelf.hot_wash, 1, 8_000),
            line(&shelf.folding, 1, 3_000), line(&shelf.ariel, 2, 1_500),
        ],
    });
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored"; 2]);
    (kit, ana, shelf, from + 2 * MINUTE)
}

/// As the app has it; the web has the pictures of `shelf` instead of the ids.
fn bought(kit: &Kit, shelf: &Shelf) -> [Value; 4] {
    let alone = |line: i64, item: &CatalogueItem, quantity| {
        json!({
            "line": line, "part": null,
            "item_id": item.id, "kind": item.kind, "name": item.name, "variant": null, "quantity": quantity,
            "package": null, "tracked": false, "queue_id": null, "asks_photo": "no", "photos": [], "no_photo": null,
            "change_waiting": false,
        })
    };
    [
        alone(1, &kit.pos.wash, 2),
        alone(2, &shelf.hot_wash, 1),
        alone(3, &shelf.folding, 1),
        alone(4, &shelf.ariel, 2),
    ]
}

async fn queued(app: &Application, ana: &Signed) -> Value {
    let answer = api_get(app, "/queue", &ana.token).await;
    answer.assert_status(200);
    answer.json()["orders"][0]["items"].take()
}

#[laravel::test]
async fn f018_as7_2_an_order_on_the_tablet_lists_all_that_was_bought(app: Application) {
    let (kit, ana, shelf, at) = sold(&app).await;
    let bought = json!(bought(&kit, &shelf));
    assert_eq!(queued(&app, &ana).await, bought);

    let early = because("released", "She wants it wet");
    let marked = [ana.record(3, "queue", at, marks(2, &[early]))];
    assert_eq!(outcomes(&app, &marked).await, ["stored"]);
    let gone = api_get(&app, "/released-orders", &ana.token).await.json();
    assert_eq!(gone["orders"][0]["items"], bought);
}

#[laravel::test]
async fn f018_as7_6_an_order_keeps_the_names_it_was_sold_under(app: Application) {
    let (kit, ana, shelf, _) = sold(&app).await;
    let owner = kit.pos.owner.id;
    let renamed = ItemChanges {
        name: Some("Power wash".to_owned()),
        ..ItemChanges::default()
    };
    let done = catalogue_items::update(owner, &shelf.hot_wash, renamed, now_ms()).await;
    done.unwrap();
    assert_eq!(queued(&app, &ana).await, json!(bought(&kit, &shelf)));
}

#[laravel::test]
async fn f018_as7_7_the_owners_queue_names_the_same_things(app: Application) {
    let (kit, _, shelf, _) = sold(&app).await;
    let page = owner_page(&app, &kit, "queue").await;
    let page = page.assert_inertia();
    let items = page.prop("orders.0.items").unwrap();
    for (item, sold) in items.as_array().unwrap().iter().zip(bought(&kit, &shelf)) {
        for field in ["kind", "name", "quantity", "package"] {
            assert_eq!(item[field], sold[field]);
        }
    }
    page.equals("orders.0.items.0.icon", Value::Null);
    page.equals("orders.0.items.3.icon", json!(shelf.ariel.icon));
    page.equals("orders.0.items.3.colour", json!(shelf.ariel.colour));
    page.equals("orders.0.runs.2.item", "Hot wash");
}

#[laravel::test]
async fn f018_as7_2_an_order_says_how_many_of_a_package_were_bought(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let shelf = shelf(&kit).await;
    let full = full(&kit, &shelf).await;
    app.travel(30.minutes());
    let from = from + 45 * MINUTE;
    let picks = [&shelf.surf, &shelf.downy];
    let sale = json!({
        "shift": { "key": key(1) }, "payment": "cash", "order_number": 1,
        "lines": [fulls(&kit, &full, 2, picks)],
    });
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, sale),
    ];
    assert_eq!(outcomes(&app, &sent).await, ["stored"; 2]);

    let wash = &kit.pos.wash;
    let expected = json!({
        "line": 1, "part": 1, "tracked": false, "queue_id": null, "asks_photo": "no", "photos": [], "no_photo": null,
        "change_waiting": false, "item_id": wash.id, "kind": "washer", "name": "Wash", "variant": null, "quantity": 2, "package": "Full",
        "package_line": { "line_no": 1, "item_id": full.id, "quantity": 2 },
    });
    assert_eq!(queued(&app, &ana).await[0], expected);

    let page = owner_page(&app, &kit, "queue").await;
    let package = json!({
        "line_no": 1, "item_id": full.id, "name": "Full", "icon": full.icon, "colour": full.colour, "quantity": 2,
        "photos": [],
    });
    let page = page.assert_inertia();
    page.equals("orders.0.items.0.package", package);
}
