//! 018 US1: a package of fixed parts on the price list, its rules on save, and what a change of it
//! leaves alone (data-model.md "A package").

use crate::f018_common;

use app::actions::catalogue_items::{self, ItemChanges};
use app::models::{CatalogueItem, ItemKind, Shop, User};
use f018_common::f014::f010::f003::{count, line_error};
use f018_common::f014::{Kit, hour};
use f018_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn fixed(item: &CatalogueItem, quantity: i64) -> Value {
    json!({ "name": null, "quantity": quantity, "items": [item.id], "usual": item.id, "queue_id": null })
}

/// The page after the owner adds `Full` at 180 with `parts`.
async fn add(app: &Application, kit: &Kit, kind: &str, parts: Value) -> AssertablePage {
    let list = kit.pos.path("/prices");
    let body = json!({ "name": "Full", "kind": kind, "price": "180", "parts": parts });
    let answer = app.post(&list).acting_as(&kit.pos.owner).from(&list);
    let answer = answer.json(&body).header("accept", "text/html");
    let answer = answer.follow_redirects();
    answer.await.assert_inertia()
}

/// The page after the owner saves `body` on `item`.
async fn save(app: &Application, kit: &Kit, item: &CatalogueItem, body: Value) -> AssertablePage {
    let path = format!("/items/{}", item.id);
    let answer = app.patch(&path).acting_as(&kit.pos.owner);
    let answer = answer.from(&kit.pos.path("/prices"));
    let answer = answer.json(&body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

async fn price(item: &CatalogueItem) -> i64 {
    item.current_price().await.unwrap().unwrap().price_minor
}

#[laravel::test]
async fn f018_as1_1_the_owner_adds_a_package_and_prices_shows_it(app: Application) {
    let (kit, ..) = hour(&app).await;
    let parts = json!([fixed(&kit.pos.wash, 1), fixed(&kit.pos.dry, 2)]);
    let page = add(&app, &kit, "package", parts.clone()).await;
    page.equals(
        "kinds",
        ["washer", "dryer", "package", "service", "product"],
    );
    let page = app.get(kit.pos.path("/prices")).acting_as(&kit.pos.owner);
    let page = page.await.assert_inertia();
    let items = page.prop("items").unwrap().as_array().unwrap().clone();
    let of = |name: &str| items.iter().find(|i| i["name"] == name).unwrap().clone();
    let full = of("Full");
    assert_eq!(full["kind"], "package");
    assert_eq!(full["icon"], "package");
    assert_eq!(full["price"]["minor"], 18_000);
    assert_eq!(full["parts"], parts);
    assert_eq!(
        (&full["unit"], &full["on_hand"]),
        (&Value::Null, &Value::Null)
    );
    assert!(of("Wash").get("parts").is_none());
}

#[laravel::test]
async fn f018_as3_1_prices_lists_the_products_of_a_choice_by_name(app: Application) {
    let (kit, ..) = hour(&app).await;
    let shelf = shelf(&kit).await;
    let [surf, tide, downy] = [&shelf.surf, &shelf.tide, &shelf.downy].map(|i| i.id);
    let choice = |items| json!({ "name": "Soap", "quantity": 1, "items": items, "usual": surf, "queue_id": null });
    let parts = json!([fixed(&kit.pos.wash, 1), choice([surf, tide, downy])]);
    let page = add(&app, &kit, "package", parts).await;
    let items = page.prop("items").unwrap().as_array().unwrap().clone();
    let full = items.iter().find(|i| i["name"] == "Full").unwrap();
    assert_eq!(full["parts"][1], choice([downy, surf, tide]));
}

#[laravel::test]
async fn f018_as1_5_a_change_is_a_new_set_and_leaves_the_price(app: Application) {
    let (kit, ..) = hour(&app).await;
    let shelf = shelf(&kit).await;
    let standard = standard(&kit).await;
    let (wash, dry) = (kit.pos.wash.id, kit.pos.dry.id);
    let prices = count("item_prices").await;

    let more = [
        fixed(&kit.pos.wash, 1),
        fixed(&kit.pos.dry, 1),
        fixed(&shelf.folding, 1),
    ];
    let page = save(&app, &kit, &standard, json!({ "parts": more })).await;
    page.missing("errors.parts");
    let now = vec![(wash, 1), (dry, 1), (shelf.folding.id, 1)];
    assert_eq!(
        sets(&standard).await,
        [now.clone(), vec![(wash, 1), (dry, 1)]]
    );
    assert_eq!(count("item_prices").await, prices);

    // The price alone leaves what is in it.
    save(&app, &kit, &standard, json!({ "price": "150" })).await;
    assert_eq!(price(&standard).await, 15_000);
    assert_eq!(sets(&standard).await[0], now);
    assert_eq!(count("package_parts").await, 5);
}

#[laravel::test]
async fn f018_as1_5_a_save_without_a_change_writes_nothing(app: Application) {
    let (kit, ..) = hour(&app).await;
    let standard = standard(&kit).await;
    let before = (count("package_parts").await, count("audit_log").await);
    let same = [fixed(&kit.pos.wash, 1), fixed(&kit.pos.dry, 1)];
    let body = json!({ "name": "Standard", "price": "130.00", "parts": same });
    save(&app, &kit, &standard, body).await;
    let after = (count("package_parts").await, count("audit_log").await);
    assert_eq!(after, before);
}

#[laravel::test]
async fn f018_as1_5_two_changes_in_one_millisecond_are_two_sets(app: Application) {
    let (kit, ..) = hour(&app).await;
    let standard = standard(&kit).await;
    let now = app::support::now_ms();
    for washes in [2, 3] {
        let changes = ItemChanges {
            parts: Some(vec![part(&kit.pos.wash, washes)]),
            ..ItemChanges::default()
        };
        let owner = kit.pos.owner.id;
        let saved = catalogue_items::update(owner, &standard, changes, now).await;
        saved.unwrap();
    }
    let wash = kit.pos.wash.id;
    assert_eq!(sets(&standard).await[..2], [[(wash, 3)], [(wash, 2)]]);
}

#[laravel::test]
async fn f018_as1_6_a_new_price_of_a_wash_leaves_the_package(app: Application) {
    let (kit, ..) = hour(&app).await;
    let standard = standard(&kit).await;
    save(&app, &kit, &kit.pos.wash, json!({ "price": "75" })).await;
    assert_eq!(price(&kit.pos.wash).await, 7_500);
    assert_eq!(price(&standard).await, 13_000);
    assert_eq!(count("package_parts").await, 2);
}

#[laravel::test]
async fn f018_as1_7_a_package_needs_two_things(app: Application) {
    let (kit, ..) = hour(&app).await;
    let few = "A package needs at least two things in it.";
    for parts in [Value::Null, json!([]), json!([fixed(&kit.pos.wash, 1)])] {
        let page = add(&app, &kit, "package", parts).await;
        assert_eq!(line_error(&page, "parts").as_deref(), Some(few));
    }
    let many = json!(vec![fixed(&kit.pos.wash, 1); 100]);
    let page = add(&app, &kit, "package", many).await;
    let most = "A package can have at most 99 lines in it.";
    assert_eq!(line_error(&page, "parts").as_deref(), Some(most));
    assert_eq!(count("package_parts").await, 0);
    // Two of one item are two things.
    let two = json!([fixed(&kit.pos.wash, 2)]);
    add(&app, &kit, "package", two)
        .await
        .missing("errors.parts");
    assert_eq!(count("package_parts").await, 1);
}

#[laravel::test]
async fn f018_fr007_every_wrong_part_is_named_at_once(app: Application) {
    let (kit, ..) = hour(&app).await;
    let shelf = shelf(&kit).await;
    let standard = standard(&kit).await;
    let retired = ItemChanges {
        active: Some(false),
        ..ItemChanges::default()
    };
    change(&kit, &shelf.folding, retired).await;
    let other = Shop::factory().create().await.unwrap();
    let theirs = CatalogueItem::factory().recycle(&other).create().await;
    let parts = json!([
        fixed(&kit.pos.wash, 0),
        fixed(&kit.pos.dry, 1),
        fixed(&kit.pos.dry, 100),
        fixed(&shelf.folding, 1),
        fixed(&standard, 1),
        fixed(&theirs.unwrap(), 1),
    ]);
    let page = add(&app, &kit, "package", parts).await;
    let said = |field: &str| line_error(&page, field).unwrap_or_default();
    assert_eq!(said("parts.0.quantity"), "Use a number from 1 to 99.");
    let twice = "Dry is already in it. Change how many instead.";
    assert_eq!(said("parts.2"), twice);
    assert_eq!(said("parts.2.quantity"), "Use a number from 1 to 99.");
    assert_eq!(said("parts.3"), "Folding is retired.");
    assert_eq!(said("parts.4"), "A package cannot be in another one.");
    assert_eq!(said("parts.5"), "Pick an item from the price list.");
    assert_eq!(line_error(&page, "parts.1"), None);
    assert_eq!(count("package_parts").await, 2);
}

/// As the form sends a choice that is not finished.
#[laravel::test]
async fn f018_as3_1_an_unfinished_choice_says_what_is_missing(app: Application) {
    let (kit, ..) = hour(&app).await;
    let shelf = shelf(&kit).await;
    let open = |name: &str, items: &[&CatalogueItem]| {
        let items: Vec<_> = items.iter().map(|i| i.id).collect();
        json!({ "name": name, "quantity": 1, "items": items, "usual": null })
    };
    let parts = json!([
        fixed(&kit.pos.wash, 1),
        open("", &[]),
        open("", &[&shelf.ariel]),
        open(" ", &[&shelf.ariel, &shelf.surf]),
        open("Detergent", &[]),
        open("Fabcon", &[&shelf.downy, &shelf.del]),
    ]);
    let page = add(&app, &kit, "package", parts).await;
    let no_name = Some("Pick one item, or name the choice.");
    let says = [
        ("parts.1", no_name),
        ("parts.2", no_name),
        ("parts.3", no_name),
        (
            "parts.4",
            Some("A choice needs two different items or more."),
        ),
        ("parts.5", Some("Say which one is the usual one.")),
        ("parts.0", None),
    ];
    for (field, message) in says {
        assert_eq!(line_error(&page, field).as_deref(), message, "{field}");
    }
    assert_eq!(count("package_parts").await, 0);
}

#[laravel::test]
async fn f018_fr002_only_a_package_has_parts(app: Application) {
    let (kit, ..) = hour(&app).await;
    let parts = json!([fixed(&kit.pos.wash, 2)]);
    let only = Some("Only a package has other items in it.");
    let page = add(&app, &kit, "service", parts.clone()).await;
    assert_eq!(line_error(&page, "parts").as_deref(), only);
    let page = save(&app, &kit, &kit.pos.dry, json!({ "parts": parts })).await;
    assert_eq!(line_error(&page, "parts").as_deref(), only);
    assert_eq!(count("package_parts").await, 0);
}

#[laravel::test]
async fn f018_as1_8_an_item_of_a_package_on_sale_is_not_retired(app: Application) {
    let (kit, ..) = hour(&app).await;
    let standard = standard(&kit).await;
    let (wash, off) = (&kit.pos.wash, json!({ "active": false }));
    let active = async || {
        let wash = CatalogueItem::find_or_fail(wash.id).await.unwrap();
        wash.active
    };
    let page = save(&app, &kit, wash, off.clone()).await;
    let one = "Wash is in Standard. Change that package first.";
    page.equals("errors.active", one);
    assert!(active().await);

    let full = package(&kit, "Full", 18_000, vec![part(wash, 2)]).await;
    let page = save(&app, &kit, wash, off.clone()).await;
    let two = "Wash is in Full and Standard. Change those packages first.";
    page.equals("errors.active", two);

    // One package without it now, the other off the list.
    let dries = json!({ "parts": [fixed(&kit.pos.dry, 2)] });
    save(&app, &kit, &standard, dries).await;
    save(&app, &kit, &full, off.clone()).await;
    save(&app, &kit, wash, off).await.missing("errors.active");
    assert!(!active().await);

    // The package comes back only when all that is in it is sold.
    let full = CatalogueItem::find_or_fail(full.id).await.unwrap();
    let page = save(&app, &kit, &full, json!({ "active": true })).await;
    let back = "Wash is retired. Put it back or change what is in Full first.";
    page.equals("errors.active", back);
    let both = json!({ "active": true, "parts": [fixed(&kit.pos.dry, 3)] });
    save(&app, &kit, &full, both).await.missing("errors.active");
    let full = CatalogueItem::find_or_fail(full.id).await.unwrap();
    assert!(full.active);
}

#[laravel::test]
async fn f018_fr001_an_attendant_sets_up_no_package(app: Application) {
    let (kit, ..) = hour(&app).await;
    let standard = standard(&kit).await;
    let ana = User::factory().attendant(kit.pos.shop.id).create().await;
    let ana = ana.unwrap();
    let parts = json!([fixed(&kit.pos.wash, 2)]);
    let body = json!({ "name": "Mine", "kind": "package", "price": "1", "parts": parts });
    let added = app.post(kit.pos.path("/prices")).acting_as(&ana);
    added.json(&body).await.assert_status(403);
    let saved = app.patch(format!("/items/{}", standard.id)).acting_as(&ana);
    saved
        .json(json!({ "parts": parts }))
        .await
        .assert_status(403);
    assert_eq!(count("package_parts").await, 2);
    let packages = CatalogueItem::query().filter(CatalogueItem::kind.eq(ItemKind::Package));
    assert_eq!(packages.count().await.unwrap(), 1);
}
