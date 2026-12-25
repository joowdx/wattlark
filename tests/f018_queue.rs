//! 018 US7: the queue names what each order was bought with, for the app and for the owner
//! (contracts/attendant-api.md, contracts/owner-web.md).

mod f018_common;

use app::actions::catalogue_items::{self, ItemChanges};
use app::models::CatalogueItem;
use app::support::now_ms;
use f018_common::f014::f010::api_get;
use f018_common::f014::*;
use f018_common::shelf;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Order 1 of two washes, a hot wash, a folding and two sachets of Ariel, none in a package.
async fn sold(app: &Application) -> (Kit, Signed, CatalogueItem, i64) {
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
    (kit, ana, shelf.hot_wash, from + 2 * MINUTE)
}

fn bought() -> Value {
    let alone = |kind, name, quantity, icon: Option<&str>, colour: Option<i64>| {
        json!({
            "kind": kind, "name": name, "quantity": quantity, "package": null,
            "tracked": false, "icon": icon, "colour": colour, "photos": [], "no_photo": null,
        })
    };
    json!([
        alone("washer", "Wash", 2, None, None),
        alone("washer", "Hot wash", 1, None, None),
        alone("service", "Folding", 1, Some("stars"), Some(12)),
        alone("product", "Ariel", 2, Some("sachet"), Some(1)),
    ])
}

async fn queued(app: &Application, ana: &Signed) -> Value {
    let answer = api_get(app, "/queue", &ana.token).await;
    answer.assert_status(200);
    answer.json()["orders"][0]["items"].take()
}

#[laravel::test]
async fn f018_as7_2_an_order_on_the_tablet_lists_all_that_was_bought(app: Application) {
    let (_kit, ana, _, at) = sold(&app).await;
    assert_eq!(queued(&app, &ana).await, bought());

    let early = because("released", "She wants it wet");
    let marked = [ana.record(3, "queue", at, marks(2, &[early]))];
    assert_eq!(outcomes(&app, &marked).await, ["stored"]);
    let gone = api_get(&app, "/released-orders", &ana.token).await.json();
    assert_eq!(gone["orders"][0]["items"], bought());
}

#[laravel::test]
async fn f018_as7_6_an_order_keeps_the_names_it_was_sold_under(app: Application) {
    let (kit, ana, hot_wash, _) = sold(&app).await;
    let owner = kit.pos.owner.id;
    let renamed = ItemChanges {
        name: Some("Power wash".to_owned()),
        ..ItemChanges::default()
    };
    let done = catalogue_items::update(owner, &hot_wash, renamed, now_ms()).await;
    done.unwrap();
    assert_eq!(queued(&app, &ana).await, bought());
}

#[laravel::test]
async fn f018_as7_7_the_owners_queue_names_the_same_things(app: Application) {
    let (kit, ..) = sold(&app).await;
    let page = app
        .get(kit.pos.path("/queue"))
        .acting_as(&kit.pos.owner)
        .await;
    let page = page.assert_inertia();
    page.equals("orders.0.items", bought());
    page.equals("orders.0.runs.2.item", "Hot wash");
}
