//! 016 US2: the icons and colours an owner can choose, what is refused, and what an item gets when
//! nothing is chosen. The rules are the server's (FR-005 to FR-008, FR-015, FR-016).

use crate::f003_common;
use crate::f016_common;

use app::models::{CatalogueItem, ItemKind};
use f003_common::count;
use f003_common::ledger::run;
use f016_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const SERVICES: [&str; 13] = [
    "stars", "shoe", "polo", "pants", "dress", "blanket", "curtain", "toy", "bag", "folded",
    "iron", "hanger", "delivery",
];
const PRODUCTS: [&str; 13] = [
    "sachet",
    "detergent",
    "powder",
    "soap",
    "pods",
    "conditioner",
    "bleach",
    "stain",
    "sheets",
    "laundry-bag",
    "brush",
    "drink",
    "snack",
];

fn keys(icons: &Value) -> Vec<&str> {
    let icons = icons.as_array().unwrap();
    icons.iter().map(|i| i["icon"].as_str().unwrap()).collect()
}

/// Adds a product of each colour straight to the store.
async fn stocked(fx: &Fx, colours: impl IntoIterator<Item = i64>) {
    for colour in colours {
        CatalogueItem::factory()
            .recycle(&fx.shop)
            .product("sachet")
            .state(move |i, _| i.colour(Some(colour)))
            .priced(1_500, fx.owner.id)
            .create()
            .await
            .unwrap();
    }
}

#[laravel::test]
async fn f016_as2_1_a_service_has_its_icons_and_every_colour(app: Application) {
    let fx = fx().await;
    let page = fx.page(&app, &fx.list()).await;
    let pictures = page.prop("pictures").unwrap();
    assert_eq!(keys(&pictures["icons"]["service"]), SERVICES);
    assert_eq!(
        pictures["icons"]["service"][9],
        json!({ "icon": "folded", "name": "Folded clothes" })
    );
    // The plain picture is the first icon; teal, a service's own colour, is the first shown.
    let colours = pictures["colours"].as_array().unwrap();
    assert_eq!(colours.len(), 13);
    assert_eq!(colours[0], json!({ "colour": 12, "name": "Teal" }));
    assert_eq!(colours[1], json!({ "colour": 0, "name": "Violet" }));
}

#[laravel::test]
async fn f016_as2_2_a_product_has_its_icons_and_a_suggested_colour(app: Application) {
    let fx = fx().await;
    let page = fx.page(&app, &fx.list()).await;
    let pictures = page.prop("pictures").unwrap();
    assert_eq!(keys(&pictures["icons"]["product"]), PRODUCTS);
    assert_eq!(page.prop("suggested_colour"), Some(&json!(0)));
    stocked(&fx, [0, 1, 3]).await;
    let page = fx.page(&app, &fx.list()).await;
    assert_eq!(page.prop("suggested_colour"), Some(&json!(2)));
}

#[laravel::test]
async fn f016_as2_5_an_item_added_without_choosing_gets_what_the_form_showed(app: Application) {
    let fx = fx().await;
    stocked(&fx, [0]).await;
    let page = fx.page(&app, &fx.list()).await;
    let suggested = page.prop("suggested_colour").unwrap().clone();
    fx.add(&app, form("Fold", "service")).await;
    fx.add(&app, form("Soap", "product")).await;
    let fold = fx.row(&app, "Fold").await;
    assert_eq!(
        (&fold["icon"], &fold["colour"]),
        (&json!("stars"), &json!(12))
    );
    let soap = fx.row(&app, "Soap").await;
    assert_eq!(
        (&soap["icon"], &soap["colour"]),
        (&json!("sachet"), &suggested)
    );
}

#[laravel::test]
async fn f016_sc002_a_name_a_kind_and_a_price_are_still_enough(app: Application) {
    let fx = fx().await;
    for kind in ["washer", "dryer", "service", "product"] {
        let page = fx.add(&app, form(kind, kind)).await.assert_inertia();
        page.missing("errors.icon").missing("errors.colour");
        fx.item(kind).await;
    }
}

#[laravel::test]
async fn f016_fr005_the_suggested_colour_is_the_least_used_one(app: Application) {
    let fx = fx().await;
    let suggested = async || {
        let page = fx.page(&app, &fx.list()).await;
        page.prop("suggested_colour").unwrap().as_i64().unwrap()
    };
    // Of several, the lowest number.
    stocked(&fx, [0, 1, 2, 5]).await;
    assert_eq!(suggested().await, 3);
    // Every one of the 12 in use: the one the fewest have. Teal is a service's.
    stocked(&fx, [3, 4, 6, 7, 8, 9, 10, 11, 0, 1, 3]).await;
    assert_eq!(suggested().await, 2);

    // A retired product counts; a service's colour and another shop's do not.
    let retired = CatalogueItem::query()
        .filter(CatalogueItem::colour.eq(2))
        .first()
        .await
        .unwrap()
        .unwrap();
    fx.change(&app, retired.id, &[("active", "0")]).await;
    assert_eq!(suggested().await, 2);
    let choice = [("icon", "shoe"), ("colour", "2")];
    fx.add(&app, with(form("Shoes", "service"), &choice)).await;
    assert_eq!(suggested().await, 2);
    let other = f016_common::fx().await;
    stocked(&other, [2, 2]).await;
    assert_eq!(suggested().await, 2);
}

#[laravel::test]
async fn f016_fr006_a_choice_outside_the_set_is_refused_and_nothing_is_saved(app: Application) {
    let fx = fx().await;
    let icons = "Choose one of the icons shown.";
    let colours = "Choose one of the colors shown.";
    let machine = "A washer or dryer item has the machine's picture.";
    for (kind, sent, value, says) in [
        ("service", "icon", "rocket", icons),
        ("product", "icon", "Soap", icons),
        ("service", "icon", "soap", "This icon is for products."),
        ("product", "icon", "shoe", "This icon is for services."),
        ("service", "colour", "13", colours),
        ("product", "colour", "-1", colours),
        ("washer", "icon", "stars", machine),
        ("washer", "colour", "0", machine),
        ("dryer", "icon", "sachet", machine),
        ("dryer", "colour", "12", machine),
    ] {
        let sent_form = with(form("New", kind), &[(sent, value)]);
        let page = fx.add(&app, sent_form).await.assert_inertia();
        page.equals(&format!("errors.{sent}"), says);
        assert_eq!(count("catalogue_items").await, 0, "{kind} {value}");
        assert_eq!(count("audit_log").await, 0, "{kind} {value}");
    }
}

#[laravel::test]
async fn f016_fr016_only_the_owner_chooses(app: Application) {
    let p = f003_common::pos().await;
    let entries = count("audit_log").await;
    let before = count("catalogue_items").await;
    let choice = [("icon", "shoe"), ("colour", "1")];
    app.post(p.path("/prices"))
        .acting_as(&p.ana)
        .form(with(form("Shoes", "service"), &choice))
        .await
        .assert_status(403);
    app.patch(format!("/items/{}", p.detergent.id))
        .acting_as(&p.ana)
        .form(choice)
        .await
        .assert_status(403);
    assert_eq!(count("catalogue_items").await, before);
    assert_eq!(count("audit_log").await, entries);
}

#[laravel::test]
async fn f016_fr015_the_history_names_the_picture_of_a_new_item(app: Application) {
    let fx = fx().await;
    let choice = [("icon", "shoe"), ("colour", "1")];
    fx.add(&app, with(form("Shoe cleaning", "service"), &choice))
        .await;
    let said = fx.history(&app).await;
    assert!(said[0].contains("color: Pink; icon: Shoe; "), "{}", said[0]);

    fx.add(&app, form("Wash", "washer")).await;
    let said = fx.history(&app).await;
    assert!(!said[0].contains("color") && !said[0].contains("icon"));
}

#[laravel::test]
async fn f016_schema_a_product_or_service_has_both_and_a_machine_item_neither(_app: Application) {
    let fx = fx().await;
    let insert = async |kind: &str, icon: &str, colour: &str| {
        let unit = if kind == "product" { "'bar'" } else { "NULL" };
        run(&format!(
            "INSERT INTO catalogue_items (id, shop_id, name, kind, unit, icon, colour, created_ms)
             VALUES ('{}', '{}', '{}', '{kind}', {unit}, {icon}, {colour}, 1)",
            laravel::str::uuid7(),
            fx.shop.id,
            laravel::str::random(12),
        ))
        .await
    };
    for kind in ["product", "service"] {
        for colour in ["0", "12"] {
            assert_eq!(insert(kind, "'soap'", colour).await, Ok(1), "{kind}");
        }
        for (icon, colour) in [
            ("'soap'", "13"),
            ("'soap'", "-1"),
            ("'soap'", "NULL"),
            ("NULL", "0"),
        ] {
            let error = insert(kind, icon, colour).await.unwrap_err();
            assert!(error.contains("CHECK"), "{error}");
        }
    }
    for kind in ["washer", "dryer"] {
        assert_eq!(insert(kind, "NULL", "NULL").await, Ok(1));
        for (icon, colour) in [("'soap'", "NULL"), ("NULL", "0"), ("'soap'", "0")] {
            let error = insert(kind, icon, colour).await.unwrap_err();
            assert!(error.contains("CHECK"), "{error}");
        }
    }
}

#[laravel::test]
async fn f016_schema_a_picture_can_change_and_the_kind_still_cannot(_app: Application) {
    let fx = fx().await;
    stocked(&fx, [0]).await;
    let set = async |what: &str| run(&format!("UPDATE catalogue_items SET {what}")).await;
    assert_eq!(set("icon = 'soap', colour = 12").await, Ok(1));
    for fixed in ["kind = 'service', unit = NULL", "created_ms = 5"] {
        let error = set(fixed).await.unwrap_err();
        assert!(error.contains("keeps"), "{error}");
    }
}

/// The drawings the pages and the app are built with are those of the set, and no others.
#[laravel::test]
async fn f016_fr001_every_icon_has_a_drawing_and_every_colour_its_two_shades(app: Application) {
    let read = |file: &str| -> Value {
        let path = format!("{}/resources/pictures/{file}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    };
    let fx = fx().await;
    let page = fx.page(&app, &fx.list()).await;
    let icons = &page.prop("pictures").unwrap()["icons"];
    let mut offered = [keys(&icons["service"]), keys(&icons["product"])].concat();
    offered.sort_unstable();
    let drawings = read("items.json");
    let mut drawn: Vec<_> = drawings.as_object().unwrap().keys().collect();
    // A package has only this one, so it is not offered (018 FR-027).
    drawn.retain(|icon| *icon != "package");
    drawn.sort_unstable();
    assert_eq!(drawn, offered);
    for pieces in drawings.as_object().unwrap().values() {
        for piece in pieces.as_array().unwrap() {
            assert!(piece["d"].is_string());
            assert_ne!(piece["fill"].is_string(), piece["stroke"].is_string());
        }
    }

    let colours = read("colours.json");
    assert_eq!(colours.as_array().unwrap().len(), 13);
    for pair in colours.as_array().unwrap() {
        assert!(pair["light"].is_string() && pair["deep"].is_string());
    }
}

#[laravel::test]
async fn f016_fr002_machine_items_keep_the_machines_picture(app: Application) {
    let fx = fx().await;
    for kind in [ItemKind::Washer, ItemKind::Dryer] {
        let name = format!("{kind:?}");
        fx.add(&app, form(&name, &name.to_lowercase())).await;
        let row = fx.row(&app, &name).await;
        assert_eq!((&row["icon"], &row["colour"]), (&json!(null), &json!(null)));
    }
}
