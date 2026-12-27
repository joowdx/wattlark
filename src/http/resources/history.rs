//! The System page's change-history rows (005 AS5-3), in the owner's words: people by name, amounts
//! as money, and none of the times, ids and codes an entry keeps for the server's own checks.

mod added;
mod queues;

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;
use serde_json::{Map, Value};

use super::{family_changes, labels, photo_changes, supply_changes, use_changes};
use crate::models::package_part::listed;
use crate::models::{Asks, AuditEntry, Shop, item_picture};
use crate::support::Money;

/// Parts of a key never shown, whatever an entry holds.
const SECRET: [&str; 3] = ["password", "ciphertext", "nonce"];
/// Keys that say nothing to the owner, or repeat the row's own words.
const INTERNAL: [&str; 8] = [
    "key", "seq", "payload", "record", "pending", "outcome", "type", "position",
];
const INTERNAL_ENDS: [&str; 3] = ["_ms", "_key", "_certain"];

/// "Machine #3f9a0c1e added — kind: washer; name: Washer 60", in its shop's time zone.
#[derive(Debug, Serialize)]
pub struct HistoryRow {
    pub id: Uuid,
    pub ts_ms: i64,
    pub time_zone: String,
    pub who: String,
    pub what: String,
}

impl HistoryRow {
    /// `shops` gives each entry its zone and currency; an entry of no shop takes the first shop's.
    pub async fn list(
        entries: Vec<AuditEntry>,
        shops: &[Shop],
        names: &HashMap<Uuid, String>,
    ) -> laravel::Result<Vec<Self>> {
        let mut of_photos = photo_changes::in_words(&entries).await?;
        let added = added::in_words(&entries).await?;
        let rows = entries.into_iter().map(|e| {
            let shop = shops
                .iter()
                .find(|s| Some(s.id) == e.shop_id)
                .or(shops.first());
            Self {
                id: e.id,
                ts_ms: e.ts_ms,
                time_zone: shop.map_or("UTC", |s| &s.time_zone).to_owned(),
                who: match e.actor_user_id {
                    None => "Server".to_owned(),
                    Some(id) => names
                        .get(&id)
                        .cloned()
                        .unwrap_or_else(|| format!("User #{}", short(id))),
                },
                what: of_photos.remove(&e.entity_id).unwrap_or_else(|| {
                    let added = added.get(&e.entity_id);
                    what(&e, added, shop.map_or("PHP", |s| &s.currency))
                }),
            }
        });
        Ok(rows.collect())
    }
}

/// `added` says what a sale added to an order.
fn what(e: &AuditEntry, added: Option<&String>, currency: &str) -> String {
    let done = match (e.entity.as_str(), e.action.as_str()) {
        ("shop", "carry_over") => "Set-up carried over from the data before".to_owned(),
        (entity, action) => format!(
            "{} #{} {}",
            labels::audit_entity(entity),
            short(e.entity_id),
            labels::audit_action(action)
        ),
    };
    match e.data_json() {
        Value::Object(mut data) => {
            let added = added.and_then(|words| added::told(words, &mut data, currency));
            let others = Some(details(&data, currency)).filter(|said| !said.is_empty());
            let said: Vec<String> = added.into_iter().chain(others).collect();
            match said.as_slice() {
                [] => done,
                some => format!("{done} — {}", some.join("; ")),
            }
        }
        _ => done,
    }
}

fn details(data: &Map<String, Value>, currency: &str) -> String {
    if let Some(said) = family_changes::in_words(data).or_else(|| queues::in_words(data)) {
        return said;
    }
    let mut shown: Vec<_> = data.iter().filter(|(k, _)| tells(k)).collect();
    shown.sort_by_key(|(k, _)| *k);
    shown
        .into_iter()
        .filter_map(|(k, v)| {
            if let Some(said) = v.as_str().and_then(|v| labels::shop_icon(k, v)) {
                return Some(said.to_owned());
            }
            match k.as_str() {
                "asks_photo" | "asks_name" => asks(k, v),
                "tracked" => tracked(v).map(str::to_owned),
                "sold" | "one_only" => way(k, v),
                "add_ons" => add_ons(v),
                "uses" => use_changes::in_words(v),
                "left_out" => supply_changes::left_out(v),
                "pack" => supply_changes::pack(data),
                "active" if data.contains_key("variant") => {
                    let on = if v.as_bool()? { "on" } else { "off" };
                    Some(format!("{}: {on}", data["variant"].as_str()?))
                }
                "variant" => None,
                "dropped" => Some("taken off the price list".to_owned()),
                _ => Some(format!(
                    "{}: {}",
                    labels::audit_field(k),
                    text(k, v, currency)?
                )),
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// `photo from Don't ask to Required`; of a new item only what it does ask for (021).
fn asks(key: &str, value: &Value) -> Option<String> {
    let what = labels::audit_field(key);
    let asks = |v: &Value| serde_json::from_value::<Asks>(v.clone()).ok();
    if let Value::Object(change) = value {
        let [from, to] = ["from", "to"].map(|at| change.get(at).and_then(asks));
        return Some(format!(
            "{what} from {} to {}",
            labels::asks(from?),
            labels::asks(to?)
        ));
    }
    asks(value)
        .filter(|asks| *asks != Asks::No)
        .map(|asks| format!("{what}: {}", labels::asks(asks)))
}

fn tracked(value: &Value) -> Option<&'static str> {
    match value {
        Value::Bool(true) => Some("tracked in the Queue"),
        Value::Object(change) if change.get("to")?.as_bool()? => Some("now tracked in the Queue"),
        Value::Object(_) => Some("no longer tracked in the Queue"),
        _ => None,
    }
}

/// `Sold: On its own → Add-on only` and `One only: off → on` (024).
fn way(key: &str, value: &Value) -> Option<String> {
    let said = |v: &Value| match v.as_bool() {
        Some(on) => Some(if on { "on" } else { "off" }),
        None => serde_json::from_value(v.clone()).ok().map(labels::sold),
    };
    let [from, to] = ["from", "to"].map(|at| value.get(at).and_then(said));
    Some(format!("{}: {} → {}", labels::audit_field(key), from?, to?))
}

/// `Add-ons: added Rush Service; removed Laces` (024).
fn add_ons(value: &Value) -> Option<String> {
    let names = |at: &str| -> Option<Vec<&str>> {
        let list = value.get(at)?.as_array()?.iter();
        Some(list.filter_map(|item| item["name"].as_str()).collect())
    };
    let (from, to) = (names("from")?, names("to")?);
    let but = |these: &[&str], those: &[&str]| -> Vec<String> {
        let only = these.iter().filter(|name| !those.contains(name));
        only.map(|name| (*name).to_owned()).collect()
    };
    let said: Vec<String> = [("added", but(&to, &from)), ("removed", but(&from, &to))]
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(what, names)| format!("{what} {}", names.join(", ")))
        .collect();
    let said: Vec<String> = said.into_iter().chain(not_for(value)).collect();
    let said = match said.as_slice() {
        [] => "in another order".to_owned(),
        some => some.join("; "),
    };
    Some(format!("Add-ons: {said}"))
}

/// `Water Repellent: not for Premium` and `Water Repellent: for all` (025).
fn not_for(value: &Value) -> Vec<String> {
    let of = |at: &str, name: &Value| -> Vec<String> {
        let mut items = value[at].as_array().into_iter().flatten();
        let item = items.find(|item| item["name"] == *name);
        let values = item.and_then(|item| item["not_for"].as_array());
        let values = values.into_iter().flatten().filter_map(Value::as_str);
        values.map(str::to_owned).collect()
    };
    let items = value["to"].as_array().into_iter().flatten();
    let said = items.filter_map(|item| {
        let (was, is) = (of("from", &item["name"]), of("to", &item["name"]));
        let name = item["name"].as_str().filter(|_| was != is)?;
        Some(match is.as_slice() {
            [] => format!("{name}: for all"),
            some => format!("{name}: not for {}", some.join(", ")),
        })
    });
    said.collect()
}

fn tells(key: &str) -> bool {
    !SECRET.iter().any(|s| key.contains(s))
        && !INTERNAL.contains(&key)
        && !INTERNAL_ENDS.iter().any(|end| key.ends_with(end))
}

/// The value as the owner reads it; None for an empty one and for an id.
fn text(key: &str, value: &Value, currency: &str) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Bool(yes) => Some(if *yes { "yes" } else { "no" }.to_owned()),
        Value::Number(n) if key.ends_with("_minor") => Some(Money(n.as_i64()?).format(currency)),
        Value::Number(n) if key == "colour" => {
            item_picture::colour_name(n.as_i64()?).map(str::to_owned)
        }
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) if s.parse::<Uuid>().is_ok() => None,
        Value::String(s) if matches!(key, "held_reason" | "step" | "others") => {
            Some(s.replace('_', " "))
        }
        Value::String(s) if key == "running" => labels::said_of_running(s).map(str::to_owned),
        Value::String(s) if key == "icon" => item_picture::icon_name(s).map(str::to_owned),
        Value::String(s) => Some(s.clone()),
        Value::Array(lines) => {
            let lines: Vec<_> = lines.iter().filter_map(sale_line).collect();
            (!lines.is_empty()).then(|| lines.join(", "))
        }
        Value::Object(change) => {
            let to = text(key, change.get("to")?, currency)?;
            // Nothing before is a first value.
            Some(match text(key, change.get("from")?, currency) {
                Some(from) => format!("{from} to {to}"),
                None => to,
            })
        }
    }
}

/// `2 × Detergent`, for one line of a recorded sale; `1 × Full (Wash, 2 × Dry)` for a package. What was
/// taken with it follows: `2 × Deep Cleaning with Rush Service and 3 × Laces`.
fn sale_line(line: &Value) -> Option<String> {
    let name = line.get("item_name")?.as_str()?;
    let rows = |of: &str| line.get(of).and_then(Value::as_array).into_iter().flatten();
    let mut sold = format!("{} × {name}", line.get("quantity")?);
    let parts: Vec<_> = rows("parts").filter_map(part).collect();
    if !parts.is_empty() {
        sold = format!("{sold} ({})", parts.join(", "));
    }
    // One add-on taken with several of the line is said once.
    let mut add_ons: Vec<(&str, i64)> = Vec::new();
    for add_on in rows("add_ons") {
        let name = add_on.get("item_name")?.as_str()?;
        let quantity = add_on.get("quantity")?.as_i64()?;
        match add_ons.iter_mut().find(|(of, _)| *of == name) {
            Some((_, taken)) => *taken += quantity,
            None => add_ons.push((name, quantity)),
        }
    }
    let add_ons: Vec<_> = add_ons.iter().map(|(name, n)| counted(name, *n)).collect();
    if add_ons.is_empty() {
        return Some(sold);
    }
    let add_ons: Vec<&str> = add_ons.iter().map(String::as_str).collect();
    Some(format!("{sold} with {}", listed(&add_ons, "and")))
}

/// One part of a package: `Wash`, or `2 × Wash`.
fn part(part: &Value) -> Option<String> {
    let name = part.get("item_name")?.as_str()?;
    Some(counted(name, part.get("quantity")?.as_i64()?))
}

fn counted(name: &str, quantity: i64) -> String {
    match quantity {
        1 => name.to_owned(),
        many => format!("{many} × {name}"),
    }
}

/// The random tail of a UUIDv7; its head is a timestamp shared by records made together.
fn short(id: Uuid) -> String {
    let s = id.to_string();
    s[s.len() - 8..].to_owned()
}
