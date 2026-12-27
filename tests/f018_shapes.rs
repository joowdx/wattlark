//! 018: what the app and the owner's pages are given about a package on the price list and in a
//! sale (contracts/attendant-api.md, contracts/owner-web.md "Page data").

use crate::f018_common;

use app::actions::package_parts::NewPart;
use app::models::CatalogueItem;
use f018_common::f014::f010::{api_get, kit, sign_in, stored};
use f018_common::f014::{Kit, opening, owner_page};
use f018_common::{ON_HAND, Shelf, holds, in_cash, line, package, part, shelf, standard};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// `Full` at 180: a wash, a dry and a detergent of three.
async fn full(kit: &Kit, shelf: &Shelf) -> CatalogueItem {
    let detergent = NewPart {
        name: Some("Detergent".to_owned()),
        quantity: 1,
        items: vec![shelf.tide.id, shelf.ariel.id, shelf.surf.id],
        usual: shelf.ariel.id,
    };
    let parts = vec![part(&kit.pos.wash, 1), part(&kit.pos.dry, 1), detergent];
    package(kit, "Full", 18_000, parts).await
}

/// Full × 2 with Surf, and one Ariel on its own.
fn two_with_surf(kit: &Kit, shelf: &Shelf, full: &CatalogueItem) -> Value {
    let parts = [
        holds(&kit.pos.wash, 1),
        holds(&kit.pos.dry, 1),
        holds(&shelf.surf, 1),
    ];
    let ariel = line(&shelf.ariel, 1, 1_500, &[]);
    in_cash(&[line(full, 2, 18_000, &parts), ariel])
}

/// What was in one of them, with each item's own price.
fn contents(kit: &Kit, shelf: &Shelf) -> [Value; 3] {
    let part = |item: &CatalogueItem, price: i64, choice: Option<&str>| {
        json!({
            "item_id": item.id, "item_name": item.name, "item_kind": item.kind, "variant": null, "quantity": 1,
            "unit_price_minor": price, "choice": choice,
            "tracked": false, "asks_photo": "no", "no_photo": null, "photos": [],
        })
    };
    [
        part(&kit.pos.wash, 6_000, None),
        part(&kit.pos.dry, 5_000, None),
        part(&shelf.surf, 1_000, Some("Detergent")),
    ]
}

/// What both price lists say is in Full: the products of a choice by name.
fn on_the_list(kit: &Kit, shelf: &Shelf) -> Value {
    let one =
        |id| json!({ "quantity": 1, "name": null, "items": [id], "usual": id, "queue_id": null });
    json!([
        one(kit.pos.wash.id),
        one(kit.pos.dry.id),
        {
            "quantity": 1, "name": "Detergent", "usual": shelf.ariel.id, "queue_id": null,
            "items": [shelf.ariel.id, shelf.surf.id, shelf.tide.id],
        },
    ])
}

const IN_ORDER: [&str; 14] = [
    "Hot wash",
    "Wash",
    "Dry",
    "Full",
    "Standard",
    "Detergent",
    "Folding",
    "Shoe cleaning",
    "Ariel",
    "Del",
    "Detergent sachet",
    "Downy",
    "Surf",
    "Tide",
];

fn names(items: &Value) -> Vec<&str> {
    let items = items.as_array().unwrap().iter();
    items.map(|i| i["name"].as_str().unwrap()).collect()
}

#[laravel::test]
async fn f018_the_tablet_gets_packages_after_washing_and_drying(app: Application) {
    let kit = kit().await;
    let shelf = shelf(&kit).await;
    standard(&kit).await;
    let full = full(&kit, &shelf).await;
    let token = sign_in(&app, "ana").await;

    let list = api_get(&app, "/catalogue", &token).await.json();
    assert_eq!(names(&list["items"]), IN_ORDER);
    let mut sold = list["items"][3].clone();
    let picture = sold.as_object_mut().unwrap();
    assert!(picture.remove("icon").is_some() && picture.remove("colour").is_some());
    let expected = json!({
        "id": full.id, "name": "Full", "kind": "package", "price_minor": 18_000,
        "parts": on_the_list(&kit, &shelf),
        "asks_photo": "no", "asks_name": "no", "tracked": false, "queue_id": null, "add_ons": [],
        "uses": [], "left_out": [], "pack": null,
    });
    assert_eq!(sold, expected);
    for item in list["items"].as_array().unwrap() {
        assert_eq!(
            item.get("parts").is_some(),
            item["kind"] == "package",
            "{item}"
        );
    }
}

#[laravel::test]
async fn f018_as2_1_the_counter_gets_packages_after_washing_and_drying(app: Application) {
    let kit = kit().await;
    let shelf = shelf(&kit).await;
    standard(&kit).await;
    full(&kit, &shelf).await;

    let page = owner_page(&app, &kit, "counter").await;
    let page = page.assert_inertia();
    let items = page.prop("items").unwrap();
    assert_eq!(names(items), IN_ORDER);
    assert_eq!(items[3]["parts"], on_the_list(&kit, &shelf));
}

#[laravel::test]
async fn f018_as5_6_a_sale_has_what_was_in_its_packages(app: Application) {
    let kit = kit().await;
    let shelf = shelf(&kit).await;
    let full = full(&kit, &shelf).await;
    let token = sign_in(&app, "ana").await;
    let shift = stored(&app, &token, "shift_open", opening()).await;
    let sale = two_with_surf(&kit, &shelf, &full);
    let answer = stored(&app, &token, "sale", sale).await;

    let left = json!({
        shelf.surf.id.to_string(): ON_HAND - 2, shelf.ariel.id.to_string(): ON_HAND - 1,
    });
    assert_eq!(answer["on_hand"], left);
    let shown = api_get(&app, "/shifts/current", &token).await.json();
    for sale in [&answer, &shown["sales"][0]] {
        assert_eq!(sale["lines"][0]["item_name"], "Full");
        assert_eq!(sale["lines"][0]["parts"], json!(contents(&kit, &shelf)));
        assert!(sale["lines"][1].get("parts").is_none(), "{sale}");
    }

    let url = format!("/shifts/{}", shift["id"].as_str().unwrap());
    let page = app
        .get(&url)
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let parts = page.prop("sales.0.lines.0.parts").unwrap();
    for (part, sold) in parts.as_array().unwrap().iter().zip(contents(&kit, &shelf)) {
        for field in ["item_id", "item_name", "item_kind", "quantity", "choice"] {
            assert_eq!(part[field], sold[field]);
        }
        assert_eq!(part["unit_price"]["minor"], sold["unit_price_minor"]);
    }
    page.equals("sales.0.lines.0.parts.0.icon", Value::Null)
        .equals("sales.0.lines.0.parts.2.icon", json!(shelf.surf.icon))
        .equals("sales.0.lines.0.parts.2.colour", json!(shelf.surf.colour))
        .equals("sales.0.lines.1.parts", json!([]));
}
