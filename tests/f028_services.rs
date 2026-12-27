//! 028 US2: the queue that a service goes to, on Prices and in what the app gets, and the queue that
//! each thing sold went to.

use crate::f028_setup;

use app::models::{CatalogueItem, SaleAddOn, SoldItem};
use app::services::QueueNews;
use f028_setup::f003::last_sale;
use f028_setup::f010::{api_get, record, refused, stored};
use f028_setup::f014::Kit;
use f028_setup::f018::{holds, in_cash, line, package, part};
use f028_setup::f024::additions::{adding, sold_later};
use f028_setup::f024::f021::asking;
use f028_setup::f024::{
    Care, DEEP, SOLE, active, assert_checked, history, in_catalogue, owner_page, row, save, says,
    selling, taken, with_add_ons,
};
use f028_setup::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// `sent`, or one part or add-on, which the app had in `queue`.
fn to(sent: Value, queue: Uuid) -> Value {
    let mut sent = asking(sent, "no", "no", true);
    sent["queue_id"] = json!(queue);
    sent
}

/// The queue that each thing of the last sale went to.
async fn went_to() -> Vec<(String, Option<Uuid>)> {
    let sold = SoldItem::of_sale(last_sale().await.id).await.unwrap();
    sold.into_iter().map(|i| (i.name, i.queue_id)).collect()
}

async fn remove(kit: &Kit, queue: &app::models::Queue) {
    let removed = app::actions::queues::remove(kit.pos.owner.id, queue).await;
    removed.unwrap();
}

#[laravel::test]
async fn f028_as2_1_a_service_goes_to_a_queue_of_the_shop_or_to_none(app: Application) {
    let (kit, care, _) = selling(&app).await;
    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    let page = owner_page(&app, &kit, "/prices").await;
    assert_eq!(names(page.prop("queues").unwrap()), ["Services", "Shoes"]);

    let page = save(&app, &kit, &care.water, json!({ "queue_id": shoes.id })).await;
    assert_saved(&page);
    let water = row(&app, &kit, "Water Repellent").await;
    assert_eq!(water["queue_id"], json!(shoes.id));
    assert_eq!(water["tracked"], true);
    let said = json!(history(&app, &kit).await).to_string();
    assert!(said.contains("Shoes"), "{said}");

    let page = save(&app, &kit, &care.water, json!({ "queue_id": "" })).await;
    assert_saved(&page);
    let water = row(&app, &kit, "Water Repellent").await;
    assert_eq!(
        (&water["queue_id"], &water["tracked"]),
        (&Value::Null, &json!(false))
    );
    assert_checked().await;
}

#[laravel::test]
async fn f028_as2_1_a_queue_of_another_shop_or_a_removed_one_is_refused(app: Application) {
    let (kit, care, token) = selling(&app).await;
    let gone = queue(&kit, "Bags", &["To do"]).await;
    remove(&kit, &gone).await;
    let other = kit.pos.other_shop.id;
    for queue in [other, gone.id] {
        let page = save(&app, &kit, &care.water, json!({ "queue_id": queue })).await;
        let said = says(&page, "queue_id");
        assert_eq!(said.as_deref(), Some("Pick a queue of this shop."));
    }
    let page = save(
        &app,
        &kit,
        &care.laces,
        json!({ "queue_id": kit.pos.shop.id }),
    )
    .await;
    assert!(says(&page, "queue_id").is_some());

    let sale = in_cash(&[to(line(&care.deep, 1, DEEP, &[]), other)]);
    refused(&app, &token, "sale", sale, "invalid").await;
}

#[laravel::test]
async fn f028_as2_2_what_was_tracked_is_in_services_and_the_rest_in_none(app: Application) {
    let (kit, _, token) = selling(&app).await;
    for (name, queue) in [
        ("Deep Cleaning", json!(kit.pos.shop.id)),
        ("Water Repellent", Value::Null),
        ("Laces", Value::Null),
    ] {
        assert_eq!(row(&app, &kit, name).await["queue_id"], queue, "{name}");
        let item = in_catalogue(&app, &token, name).await;
        assert_eq!(item["queue_id"], queue, "{name}");
    }
}

#[laravel::test]
async fn f028_as2_3_the_app_gets_the_queues_and_that_of_each_part(app: Application) {
    let (kit, care, token) = selling(&app).await;
    let shoes = queue(&kit, "Shoes", &["To do", "Cleaning"]).await;
    let gone = queue(&kit, "Bags", &["To do"]).await;
    remove(&kit, &gone).await;
    let parts = vec![part(&care.deep, 1), part(&care.water, 1)];
    package(&kit, "Fresh pair", 40_000, parts).await;
    goes_to(&kit, &care.water, Some(shoes.id)).await;

    let has = api_get(&app, "/catalogue", &token).await.json();
    assert_eq!(names(&has["queues"]), ["Services", "Shoes", "Bags"]);
    assert_eq!(has["queues"][0]["original"], true);
    assert_eq!(names(&has["queues"][1]["steps"]), ["To do", "Cleaning"]);
    let has_services = |n: usize| has["queues"][n]["has_services"] == true;
    assert!(has_services(0) && has_services(1) && !has_services(2));
    assert!(has["queues"][2]["removed_ms"].is_i64());
    let package = in_catalogue(&app, &token, "Fresh pair").await;
    let parts = package["parts"].as_array().unwrap();
    assert_eq!(parts[0]["queue_id"], json!(kit.pos.shop.id));
    assert_eq!(parts[1]["queue_id"], json!(shoes.id));
}

#[laravel::test]
async fn f028_as2_4_a_new_sale_goes_to_the_new_queue_and_an_old_one_stays(app: Application) {
    let (kit, care, token) = selling(&app).await;
    let first = kit.pos.shop.id;
    // An app from before 028 says no queue.
    let old = asking(line(&care.deep, 1, DEEP, &[]), "optional", "no", true);
    stored(&app, &token, "sale", in_cash(&[old])).await;
    let old = last_sale().await;
    let expected = |queue| vec![("Deep Cleaning".to_owned(), Some(queue))];
    assert_eq!(went_to().await, expected(first));

    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    goes_to(&kit, &care.deep, Some(shoes.id)).await;
    let new = to(line(&care.deep, 1, DEEP, &[]), shoes.id);
    stored(&app, &token, "sale", in_cash(&[new])).await;
    assert_eq!(went_to().await, expected(shoes.id));
    let kept = SoldItem::of_sale(old.id).await.unwrap();
    assert_eq!(kept[0].queue_id, Some(first));
    assert_checked().await;
}

#[laravel::test]
async fn f028_as2_4_what_is_in_a_package_goes_to_queues_of_its_own(app: Application) {
    let (kit, care, token) = selling(&app).await;
    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    goes_to(&kit, &care.water, Some(shoes.id)).await;
    let parts = vec![part(&care.deep, 1), part(&care.water, 1)];
    let pair = package(&kit, "Fresh pair", 40_000, parts).await;
    let first = kit.pos.shop.id;
    let parts = [
        to(holds(&care.deep, 1), first),
        to(holds(&care.water, 1), shoes.id),
    ];
    let sale = in_cash(&[line(&pair, 1, 40_000, &parts)]);
    stored(&app, &token, "sale", sale).await;
    let mut went = went_to().await;
    went.sort();
    let expected = [("Deep Cleaning", first), ("Water Repellent", shoes.id)];
    assert_eq!(
        went,
        expected.map(|(name, queue)| (name.to_owned(), Some(queue)))
    );
    assert_checked().await;
}

#[laravel::test]
async fn f028_as2_4_an_add_on_goes_to_its_own_queue_at_once_and_later(app: Application) {
    let (kit, care, token) = selling(&app).await;
    let soles = queue(&kit, "Soles", &["To do"]).await;
    goes_to(&kit, &care.sole, Some(soles.id)).await;
    let sole = |piece| to(taken(piece, &care.sole, 1, SOLE), soles.id);
    let deep = to(line(&care.deep, 2, DEEP, &[]), kit.pos.shop.id);
    let order = sold_later(&app, &token, &[with_add_ons(deep, &[sole(1)])]).await;
    stored(&app, &token, "sale", adding(&order, &[sole(2)])).await;
    let later = last_sale().await;
    for sale in [order.sale_id, later.id] {
        let add_ons = SaleAddOn::of([sale]).await.unwrap();
        assert_eq!(add_ons.len(), 1);
        assert_eq!(add_ons[0].queue_id, Some(soles.id));
    }
    assert_checked().await;
}

#[laravel::test]
async fn f028_as2_4_a_sale_made_offline_keeps_its_queue_when_that_was_removed(app: Application) {
    let (kit, care, token) = selling(&app).await;
    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    remove(&kit, &shoes).await;
    let sold = to(line(&care.deep, 1, DEEP, &[]), shoes.id);
    record(&app, &token, "sale", in_cash(&[sold]))
        .await
        .assert_ok();
    let expected = vec![("Deep Cleaning".to_owned(), Some(shoes.id))];
    assert_eq!(went_to().await, expected);
    assert_checked().await;
}

#[laravel::test]
async fn f028_as2_1_a_retired_service_comes_back_without_its_removed_queue(app: Application) {
    let (kit, care, _) = selling(&app).await;
    let [shoes, bags] = [
        queue(&kit, "Shoes", &["To do"]).await,
        queue(&kit, "Bags", &["To do"]).await,
    ];
    goes_to(&kit, &care.water, Some(shoes.id)).await;
    goes_to(&kit, &care.sole, Some(bags.id)).await;
    active(&kit, &care.water, false).await;
    active(&kit, &care.sole, false).await;
    remove(&kit, &shoes).await;
    active(&kit, &care.water, true).await;
    active(&kit, &care.sole, true).await;
    let now = async |item: &CatalogueItem| {
        let item = CatalogueItem::find_or_fail(item.id).await.unwrap();
        (item.tracked, item.queue_id)
    };
    assert_eq!(now(&care.water).await, (false, None));
    assert_eq!(now(&care.sole).await, (true, Some(bags.id)));
    assert_checked().await;
}

#[laravel::test]
async fn f028_as2_3_the_devices_hear_that_a_service_goes_to_another_queue(app: Application) {
    let (kit, care, _) = selling(&app).await;
    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    let news = app.resolve::<QueueNews>().await;
    let shop = kit.pos.shop.id;
    let queue_was = news.revision(shop);
    goes_to(&kit, &care.water, Some(shoes.id)).await;
    assert!(news.revision(shop) > queue_was);
    let has_services = async || on_page(&app, &kit).await.0[1]["has_services"].clone();
    assert_eq!(has_services().await, true);

    let queue_was = news.revision(shop);
    active(&kit, &care.water, false).await;
    assert!(news.revision(shop) > queue_was);
    assert_eq!(has_services().await, false);

    // A price is no news for the queue.
    let queue_was = news.revision(shop);
    f024::reprice(&kit, &care.deep, DEEP + 100).await;
    assert_eq!(news.revision(shop), queue_was);
}

#[laravel::test]
async fn f028_as2_1_variants_go_to_the_queue_of_their_item(app: Application) {
    let (kit, care, _): (Kit, Care, String) = selling(&app).await;
    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    let on = |value: i64| json!({ "values": [value], "on": true, "price_minor": 12_000 });
    let sizes = json!([{ "name": "Size", "values": [{ "name": "S" }, { "name": "L" }] }]);
    let body = json!({
        "queue_id": shoes.id,
        "variants": { "options": sizes, "variants": [on(1), on(2)], "present": [1] },
    });
    let url = format!("/items/{}/variants", care.water.id);
    assert_saved(&sent(&app, &kit, "PUT", &url, body).await);
    let all = CatalogueItem::query()
        .filter(CatalogueItem::listed(kit.pos.shop.id))
        .filter(CatalogueItem::queue_id.eq(shoes.id));
    assert_eq!(all.count().await.unwrap(), 2);
    assert_checked().await;
}
