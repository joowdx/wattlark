//! 028 tells of each queue of the owner's own beside the laundry, and lists what is sold in the
//! owner's order. A page is put in its form of before here, so that every figure is still compared.
//! No order of the two weeks had anything in a queue of services.

use serde_json::{Map, Value, json};

/// What tells of the queues, their steps and the things in them. It is left out before the ids
/// get their names, which go by the order in which they are seen.
const OF_THE_QUEUES: [&str; 5] = ["queue_id", "queues", "releases", "step_name", "things"];
/// The kinds as Prices listed them before.
const KINDS: [&str; 5] = ["package", "washer", "dryer", "service", "product"];

pub fn before(name: &str, mut page: Value) -> Value {
    match name {
        "queue" => page["has_services"] = json!(page["queues"].as_array().unwrap().len() > 1),
        "counter" => assert!(page.as_object_mut().unwrap().remove("kinds").is_some()),
        "prices" => in_the_order_of_before(&mut page),
        _ => {}
    }
    each(&mut page, &|map| {
        if map.contains_key("laundry") {
            assert_eq!(others(map), 0, "no other queue has anything of it");
            map.insert("services".into(), Value::Null);
            if let Some(laundry) = map["laundry"].as_object_mut() {
                laundry.remove("loads");
            }
        }
        if let Some(open) = map.remove("open_pieces") {
            let open = !open.as_array().unwrap().is_empty();
            map.insert("photos_open".into(), open.into());
        }
        map.retain(|key, _| !OF_THE_QUEUES.contains(&key.as_str()));
    });
    page
}

/// In how many queues beside the laundry an order is.
fn others(order: &Map<String, Value>) -> usize {
    order["queues"].as_array().unwrap().len()
}

fn in_the_order_of_before(prices: &mut Value) {
    let place = |kind: &Value| KINDS.iter().position(|known| kind == known).unwrap();
    let kinds = prices["kinds"].as_array_mut().unwrap();
    kinds.sort_by_key(place);
    let items = prices["items"].as_array_mut().unwrap();
    items.sort_by_key(|item| item["name"].as_str().unwrap().to_owned());
}

fn each(value: &mut Value, change: &dyn Fn(&mut Map<String, Value>)) {
    match value {
        Value::Object(map) => {
            change(map);
            map.values_mut().for_each(|v| each(v, change));
        }
        Value::Array(list) => list.iter_mut().for_each(|v| each(v, change)),
        _ => {}
    }
}
