//! What a save did to what an item uses (027), in the words of the change history: `Uses: added
//! Ariel, 1 sachet`, `Uses: Shoe Cleaner 20 ml → 30 ml`.

use serde_json::Value;

use crate::support::numbers::grouped;

/// From the `uses` of an entry of an item; None for anything else.
pub(super) fn in_words(change: &Value) -> Option<String> {
    let [from, to] = ["from", "to"].map(|at| change.get(at).and_then(Value::as_array));
    let (from, to) = (from?, to?);
    let mut said: Vec<String> = to.iter().filter_map(|used| kept(from, used)).collect();
    let gone = from
        .iter()
        .filter(|was| !paused(was) && of(to, was).is_none());
    said.extend(gone.map(|was| format!("removed {}", name(was))));
    Some(match said.as_slice() {
        [] => "Uses: in another order".to_owned(),
        some => format!("Uses: {}", some.join("; ")),
    })
}

/// What changed on a product that is used now; None when nothing did.
fn kept(from: &[Value], used: &Value) -> Option<String> {
    let (name, now) = (name(used), amount(used));
    let Some(was) = of(from, used) else {
        return Some(format!("added {name}, {now}"));
    };
    match (paused(was), paused(used)) {
        (false, true) => Some(format!("no {name} while it is retired")),
        (true, false) => Some(format!("{name} again, {now}")),
        _ if was["amount"] != used["amount"] => Some(format!("{name} {} → {now}", amount(was))),
        _ => None,
    }
}

fn of<'a>(list: &'a [Value], used: &Value) -> Option<&'a Value> {
    list.iter().find(|one| one["id"] == used["id"])
}

fn paused(used: &Value) -> bool {
    used["paused"] == true
}

fn name(used: &Value) -> &str {
    used["name"].as_str().unwrap_or_default()
}

/// `1,250 ml`, or the bare number of a product without a unit.
fn amount(used: &Value) -> String {
    let units = grouped(used["amount"].as_u64().unwrap_or_default());
    match used["unit"].as_str() {
        Some(unit) => format!("{units} {unit}"),
        None => units,
    }
}
