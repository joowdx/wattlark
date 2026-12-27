//! What a save did to the options of an item (025), in the words of the change history: `Now comes in
//! Size: 100 ml, 200 ml`, `Size: added 300 ml`, `Size: 200 ml → 250 ml`.

use serde_json::{Map, Value};

/// From the entry of an item with variants; None for any other entry.
pub(super) fn in_words(data: &Map<String, Value>) -> Option<String> {
    let change = data.get("family")?.as_object()?;
    let [from, to] = ["from", "to"].map(|at| change.get(at).filter(|v| v.is_object()));
    let said = match (from, to) {
        (None, Some(to)) => {
            let comes = format!("Now comes in {}", every(&options(to)));
            let until = data.get("present").and_then(Value::as_str);
            match until {
                Some(until) => vec![format!("{comes}. Until now it was {until}")],
                None => vec![comes],
            }
        }
        (Some(from), Some(to)) => {
            let mut said = changes(from, to);
            let until = data.get("present").and_then(Value::as_str);
            said.extend(until.map(|until| format!("Until now it was {until}")));
            said
        }
        (Some(from), None) => vec![format!("No longer comes in {}", every(&options(from)))],
        (None, None) => return None,
    };
    Some(said.join("; "))
}

fn changes(from: &Value, to: &Value) -> Vec<String> {
    let mut said = Vec::new();
    if name(from) != name(to) {
        said.push(format!("{} → {}", name(from), name(to)));
    }
    let (before, after) = (options(from), options(to));
    let new: Vec<&Value> = without(&after, &before);
    if !new.is_empty() {
        said.push(format!("Now comes in {}", every(&new)));
    }
    let gone = without(&before, &after);
    said.extend(gone.iter().map(|gone| format!("{}: removed", name(gone))));
    for option in &after {
        let Some(was) = before.iter().find(|was| was["id"] == option["id"]) else {
            continue;
        };
        if name(was) != name(option) {
            said.push(format!("{} → {}", name(was), name(option)));
        }
        let of_values = list_changes(&values(was), &values(option));
        said.extend(of_values.map(|said| format!("{}: {said}", name(option))));
    }
    if new.is_empty() && gone.is_empty() && moved(&before, &after) {
        said.push("Options in another order".to_owned());
    }
    said
}

/// `added 300 ml, 200 ml → 250 ml, removed 50 ml`.
fn list_changes(before: &[&Value], after: &[&Value]) -> Option<String> {
    let mut said = Vec::new();
    let new = without(after, before);
    if !new.is_empty() {
        said.push(format!("added {}", names(&new)));
    }
    for value in after {
        let was = before.iter().find(|was| was["id"] == value["id"]);
        if let Some(was) = was.filter(|was| name(was) != name(value)) {
            said.push(format!("{} → {}", name(was), name(value)));
        }
    }
    let gone = without(before, after);
    if !gone.is_empty() {
        said.push(format!("removed {}", names(&gone)));
    }
    if moved(before, after) {
        said.push("in another order".to_owned());
    }
    (!said.is_empty()).then(|| said.join(", "))
}

/// Whether those that stayed changed places with each other.
fn moved(before: &[&Value], after: &[&Value]) -> bool {
    let stayed = |of: &[&Value], other: &[&Value]| -> Vec<Value> {
        let ids = of.iter().map(|one| one["id"].clone());
        ids.filter(|id| other.iter().any(|one| one["id"] == *id))
            .collect()
    };
    stayed(before, after) != stayed(after, before)
}

/// Those of `these` that are not in `others`.
fn without<'a>(these: &[&'a Value], others: &[&Value]) -> Vec<&'a Value> {
    let is_new = |one: &&&Value| others.iter().all(|other| other["id"] != one["id"]);
    these.iter().filter(is_new).copied().collect()
}

fn every(options: &[&Value]) -> String {
    let one = |option: &&Value| format!("{}: {}", name(option), names(&values(option)));
    options.iter().map(one).collect::<Vec<_>>().join("; ")
}

fn names(of: &[&Value]) -> String {
    of.iter()
        .map(|one| name(one))
        .collect::<Vec<_>>()
        .join(", ")
}

fn name(of: &Value) -> &str {
    of["name"].as_str().unwrap_or_default()
}

fn options(family: &Value) -> Vec<&Value> {
    family["options"].as_array().into_iter().flatten().collect()
}

fn values(option: &Value) -> Vec<&Value> {
    option["values"].as_array().into_iter().flatten().collect()
}
