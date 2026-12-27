//! 028: the JSON that the app and the pages read (contracts/attendant-api.md and
//! contracts/owner-web.md, "What the pages are given").

use crate::f028_orders;

use f028_orders::f014::f010::api_get;
use f028_orders::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn keys(of: &Value) -> Vec<&str> {
    let mut keys: Vec<_> = of.as_object().unwrap().keys().collect();
    keys.sort();
    keys.into_iter().map(String::as_str).collect()
}

/// Order 1 with a wash and two pairs: the first pair in Cleaning, then released with the wash.
async fn partly_released(app: &Application) -> Orders<'_> {
    let o = Orders::on(app).await;
    o.sold(1, &[o.washes(1), o.pairs(2)]).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Cleaning", &[item(2, 1)])])
        .await;
    let out = [item(2, 1), load("washer", 1)];
    o.marked(1, &[release_because(&out, "Picked up early")])
        .await;
    o
}

#[laravel::test]
async fn f028_fr002_the_app_reads_the_same_queues_with_the_catalogue_and_the_orders(
    app: Application,
) {
    let o = Orders::on(&app).await;
    let catalogue = api_get(&app, "/catalogue", o.token()).await.json();
    let queue = api_get(&app, "/queue", o.token()).await.json();
    assert_eq!(catalogue["queues"], queue["queues"]);

    let shoes = &catalogue["queues"][1];
    let steps = o.shoes.steps.iter().enumerate().map(|(place, step)| {
        json!({
            "id": step.id,
            "name": step.name,
            "place": place,
            "created_ms": step.created_ms,
            "removed_ms": null,
            "before_id": null,
        })
    });
    let expected = json!({
        "id": o.shoes.queue.id,
        "name": "Shoes",
        "place": shoes["place"],
        "original": false,
        "has_services": false,
        "removed_ms": null,
        "steps": steps.collect::<Vec<_>>(),
    });
    assert_eq!(*shoes, expected);
    let original = &catalogue["queues"][0];
    assert_eq!(original["original"], true);
    let in_progress = &original["steps"][1];
    assert_eq!(in_progress["name"], "In progress");
    assert_eq!(
        in_progress["id"], original["id"],
        "for marks from before 028"
    );

    let kinds = json!(["washer", "dryer", "package", "service", "product"]);
    assert_eq!(catalogue["kinds"], kinds);
    let items = catalogue["items"].as_array().unwrap();
    assert!(items.iter().all(|i| i.get("queue_id").is_some()));
}

#[laravel::test]
async fn f028_fr012_the_app_reads_what_each_mark_took(app: Application) {
    let o = partly_released(&app).await;
    let queue = api_get(&app, "/queue", o.token()).await.json();
    let order = &queue["orders"][0];
    assert_eq!(order["items"][1]["queue_id"], json!(o.shoes.queue.id));

    let entries = order["entries"].as_array().unwrap();
    let marked = &entries[0];
    assert_eq!(marked["step"], "started");
    assert_eq!(marked["queue_id"], json!(o.shoes.queue.id));
    assert_eq!(marked["from_step_id"], json!(at(&o.shoes, "To do")));
    assert_eq!(marked["to_step_id"], json!(at(&o.shoes, "Cleaning")));
    assert_eq!(marked["step_name"], "Cleaning");
    assert_eq!(marked["things"], json!([item(2, 1)]));

    let released = &entries[1];
    assert_eq!(released["step"], "released");
    assert_eq!(released["reason"], "Picked up early");
    let things = released["things"].as_array().unwrap();
    assert_eq!(things.len(), 2);
    assert!(things.contains(&item(2, 1)) && things.contains(&load("washer", 1)));
}

#[laravel::test]
async fn f028_fr016_the_page_reads_the_things_the_loads_and_the_releases(app: Application) {
    let o = partly_released(&app).await;
    let row = o.row("orders", 1).await.unwrap();

    let part = &row["queues"][0];
    assert_eq!(keys(part), ["queue_id", "since_ms", "step", "things"]);
    let first = &part["things"][0];
    let named = [
        "by",
        "released",
        "since_ms",
        "step",
        "step_name",
        "thing",
        "undoes_next",
    ];
    assert_eq!(keys(first), named);
    assert_eq!(first["thing"], item(2, 1));
    assert_eq!(first["step"], json!(at(&o.shoes, "Cleaning")));

    let release = &row["releases"][0];
    let named = ["by", "device", "early", "id", "ms", "reason", "things"];
    assert_eq!(keys(release), named);
    assert_eq!(first["released"], release["id"]);
    assert_eq!(part["things"][1]["released"], Value::Null);

    let load_1 = &row["laundry"]["loads"][0];
    assert_eq!(keys(load_1), ["no", "released", "things"]);
    assert_eq!(load_1["things"], json!([load("washer", 1)]));
    assert_eq!(load_1["released"], release["id"]);
    assert_eq!(row["released"], Value::Null, "one pair is still here");
}
