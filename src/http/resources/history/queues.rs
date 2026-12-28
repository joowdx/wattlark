//! What the owner changed in the queues, or in the order of the kinds (028), in the words of the
//! change history: `Queue Shoes: step Drying added`, `Queue Services is now called Shoes`.

use serde::Deserialize;
use serde_json::{Map, Value};

use super::super::labels;
use crate::models::ItemKind;

/// From such an entry of the shop; None for any other entry.
pub(super) fn in_words(data: &Map<String, Value>) -> Option<String> {
    if let Some(queue) = data.get("queue").filter(|queue| queue["steps"].is_array()) {
        return Some(change(queue, data.get("was")));
    }
    if let Some(queues) = data.get("queues").and_then(Value::as_array) {
        let names: Vec<_> = queues.iter().map(|queue| text(&queue["name"])).collect();
        return Some(format!("Order of the queues: {}", names.join(", ")));
    }
    if let Some(networks) = data.get("networks").and_then(Value::as_array) {
        let names: Vec<_> = networks.iter().map(text).collect();
        return Some(match names.as_slice() {
            [] => "No other networks searched for meters".to_owned(),
            some => format!("Other networks searched for meters: {}", some.join(", ")),
        });
    }
    let kinds = Vec::<ItemKind>::deserialize(data.get("kinds")?).ok()?;
    let names: Vec<_> = kinds.into_iter().map(labels::kinds_of).collect();
    Some(format!("Order on Sale: {}", names.join(", ")))
}

fn change(queue: &Value, was: Option<&Value>) -> String {
    let name = text(&queue["name"]);
    let names = |steps: Vec<&Value>| {
        let names: Vec<_> = steps.iter().map(|step| text(&step["name"])).collect();
        names.join(", ")
    };
    if queue["removed"] == true {
        return format!("Queue {name} removed");
    }
    let Some(was) = was else {
        return format!("Queue {name} added: {}", names(in_use(queue)));
    };
    let mut said = Vec::new();
    if was["name"] != queue["name"] {
        said.push(format!("Queue {} is now called {name}", text(&was["name"])));
    }
    let (before, after) = (in_use(was), in_use(queue));
    let find = |steps: &[&Value], step: &Value| steps.iter().any(|s| s["id"] == step["id"]);
    let mut steps = Vec::new();
    for step in &after {
        let old = before.iter().find(|old| old["id"] == step["id"]);
        match old {
            None => steps.push(format!("step {} added", text(&step["name"]))),
            Some(old) if old["name"] != step["name"] => {
                let (from, to) = (text(&old["name"]), text(&step["name"]));
                steps.push(format!("step {from} is now called {to}"));
            }
            Some(_) => {}
        }
    }
    let gone = before.iter().filter(|step| !find(&after, step));
    steps.extend(gone.map(|step| format!("step {} removed", text(&step["name"]))));
    let ids = |these: &[&Value], those: &[&Value]| -> Vec<Value> {
        let both = these.iter().filter(|step| find(those, step));
        both.map(|step| step["id"].clone()).collect()
    };
    if ids(&before, &after) != ids(&after, &before) {
        steps.push(format!("the steps are now {}", names(after)));
    }
    if !steps.is_empty() {
        said.push(format!("Queue {name}: {}", steps.join("; ")));
    }
    said.join(". ")
}

/// The steps in use, by place.
fn in_use(queue: &Value) -> Vec<&Value> {
    let steps = queue["steps"].as_array().into_iter().flatten();
    let mut steps: Vec<_> = steps.filter(|step| step["removed"] != true).collect();
    steps.sort_by_key(|step| step["place"].as_i64());
    steps
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
