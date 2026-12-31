//! 022 SC-007: what the owner reads is the same before and after meters became meters. A shop
//! filled from fixed data at a fixed time: two weeks of readings, cycles, losses of every cause, a
//! meter that is off, one that was replaced, sales, orders and changes. The figures of every page
//! are in `fixtures/figures_before_022.json`, written by the code as it was before 022 and never
//! again; there was no export then.

use crate::f014_common;
use crate::f022_common::moved;
use crate::f022_common::past;
use crate::f022_common::queues;

use std::collections::HashMap;
use std::path::Path;

use f014_common::Floor;
use laravel::testing::prelude::*;
use serde_json::{Map, Value, json};

/// What 022 calls something else, as in its data-model.md "Names": before, and now. Only a whole
/// word of an address, a key or a value is compared through it.
const NAMES: [(&str, &str); 19] = [
    ("device", "meter"),
    ("devices", "meters"),
    ("device_id", "meter_id"),
    ("device_id", "channel_id"),
    ("device_disabled", "meter_disabled"),
    ("device_enabled", "meter_enabled"),
    ("replaced_device_id", "replaced_meter_id"),
    ("replaced_device_id", "replaced_channel_id"),
    ("wrong_device", "wrong_meter"),
    ("no_plug", "no_meter"),
    ("tapo.p110m", "tapo"),
    ("fake.plug", "simulated"),
    ("plug_changed", "meter_changed"),
    ("plug_disabled", "meter_disabled"),
    ("plug_error", "meter_error"),
    ("plug_restarted", "meter_restarted"),
    ("plug_unreachable", "meter_unreachable"),
    ("plugs", "meters"),
    ("api plugs", "api meters"),
];

/// What a page tells beside the figures of before: 026 the payments to check, 024 the add-ons,
/// 025 the variants.
const NEW: [&str; 17] = [
    "channel_id",
    "paymentsToCheck",
    "add_ons",
    "as_add_on",
    "item_id",
    "items",
    "offered_by",
    "one_only",
    "picked_in",
    "sold",
    "families",
    "family",
    "retired_with_item",
    "variant",
    "variants",
    "was_sold",
    "in_use",
];

/// What 027 tells: what an item uses, what a sale used and what a product comes in.
const NEW_WITH_USES: [&str; 5] = ["uses", "used", "used_by", "left_out", "pack"];

/// What 030 tells: whether an item can be deleted, and what it goes from with it.
const NEW_WITH_DELETE: [&str; 2] = ["never_sold", "goes_from"];
/// What 022 FR-030 added later: the other networks that a scan searches.
const NEW_WITH_NETWORKS: [&str; 1] = ["networks"];
/// What 031 tells: which version the server has, and whether a newer one is out.
const NEW_WITH_VERSIONS: [&str; 2] = ["server_version", "newest_release"];

/// What 022 tells of a meter itself, none of which is a figure: as the owner knows it and no longer
/// as the program stores it (contracts/http.md). By the place it stands in, and its keys.
const OF_A_METER: [(&str, &[&str]); 5] = [
    ("meter", &SHOWN),
    ("unassigned", &SHOWN),
    ("meters", &LISTED),
    ("accounts", &ACCOUNT),
    (
        "",
        &[
            "drivers",
            "vendors",
            "supported",
            "server_now_ms",
            "threshold_ms",
        ],
    ),
];
const SHOWN: [&str; 5] = ["channel", "channels", "maker", "kind", "name"];
const LISTED: [&str; 21] = [
    "id",
    "shop_id",
    "driver",
    "account_id",
    "machine_id",
    "channel",
    "channels",
    "maker",
    "kind",
    "name",
    "power_w",
    "app",
    "has_switch",
    "sign_in",
    "password_set_ms",
    "password_needed",
    "open",
    "last_ip",
    "state",
    "word",
    "ip",
];
const ACCOUNT: [&str; 5] = ["shop_id", "vendor", "status", "password_set_ms", "maker"];

/// What the computer that answers says of itself: its certificate, and the program's name.
const OF_THE_COMPUTER: [&str; 2] = ["fingerprint", "head"];

const FIGURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/figures_before_022.json"
);

#[laravel::test]
async fn f022_sc007_the_figures_of_every_page_are_as_before(app: Application) {
    let past = Box::pin(past::two_weeks(&app)).await;
    let now = Box::pin(figures(&past.floor, &past)).await;
    if !Path::new(FIGURES).exists() {
        let text = serde_json::to_string_pretty(&now).unwrap();
        std::fs::write(FIGURES, text + "\n").unwrap();
        return;
    }
    assert_same("", &moved::before(before()), &moved::now(now));
}

#[laravel::test]
async fn f022_as1_6_the_history_says_meter_and_keeps_time_person_and_details(app: Application) {
    let past = Box::pin(past::two_weeks(&app)).await;
    let now = &Box::pin(figures(&past.floor, &past)).await["api audit"];
    let before = &before()["api audit"];
    let mut meters = 0;
    for (was, is) in before
        .as_array()
        .unwrap()
        .iter()
        .zip(now.as_array().unwrap())
    {
        if was["entity"] != "device" {
            continue;
        }
        meters += 1;
        assert_eq!(is["entity"], "meter");
        for same in ["ts_ms", "actor_user_id", "entity_id", "action"] {
            assert_eq!(was[same], is[same], "{same}");
        }
        assert_same("details", &was["data"], &is["data"]);
    }
    assert_eq!(meters, 6, "five were added and one was disabled");

    let (mut shown, mut older) = (String::new(), Some(String::new()));
    while let Some(before) = older {
        let page = past.floor.app.get(format!("/system?before={before}"));
        let page = page.acting_as(&past.floor.p.owner).await;
        let page = page.assert_inertia();
        shown += &page.prop("history").unwrap().to_string();
        let next = page.prop("older_before").and_then(Value::as_str);
        older = next.map(str::to_owned);
    }
    assert!(
        shown.contains("Meter") && !shown.contains("Plug"),
        "{shown}"
    );
}

fn before() -> Value {
    serde_json::from_str(&std::fs::read_to_string(FIGURES).unwrap()).unwrap()
}

fn assert_same(at: &str, before: &Value, now: &Value) {
    let mut other = Vec::new();
    compare(at, before, now, &mut other);
    let shown = other.iter().take(20).cloned().collect::<Vec<_>>();
    assert!(
        other.is_empty(),
        "{} differ:\n{}",
        other.len(),
        shown.join("\n")
    );
}

/// Puts into `other` where two answers differ, which a whole page would hide.
fn compare(at: &str, before: &Value, now: &Value, other: &mut Vec<String>) {
    match (before, now) {
        (Value::Object(a), Value::Object(b)) => {
            let mut known = Vec::new();
            for (key, value) in a {
                match b
                    .keys()
                    .find(|k| *k == key)
                    .or_else(|| b.keys().find(|k| renamed(key, k)))
                {
                    Some(key) => {
                        known.push(key);
                        if OF_THE_COMPUTER.contains(&key.as_str()) {
                            continue;
                        }
                        compare(&format!("{at}.{key}"), value, &b[key], other);
                    }
                    None if of_a_meter(at, key) => {}
                    None => other.push(format!("{at}.{key} is gone")),
                }
            }
            let new = b.keys().filter(|key| {
                !known.contains(key)
                    && !NEW.contains(&key.as_str())
                    && !NEW_WITH_USES.contains(&key.as_str())
                    && !NEW_WITH_DELETE.contains(&key.as_str())
                    && !NEW_WITH_NETWORKS.contains(&key.as_str())
                    && !NEW_WITH_VERSIONS.contains(&key.as_str())
                    && !of_a_meter(at, key)
            });
            other.extend(new.map(|key| format!("{at}.{key} is new")));
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                compare(&format!("{at}.{i}"), a, b, other);
            }
        }
        (Value::String(a), Value::String(b)) if renamed(a, b) || in_words(a) == *b => {}
        _ if before == now => {}
        _ => other.push(format!("{at}: {before:.300} is {now:.300}")),
    }
}

/// Whether `key` at `at` describes a meter or an account, or, for the page Meters, its lists.
fn of_a_meter(at: &str, key: &str) -> bool {
    let place = at
        .split('.')
        .rev()
        .find(|part| part.parse::<usize>().is_err());
    let place = if at == ".meters" {
        ""
    } else {
        place.unwrap_or(at)
    };
    let place = if place == "api devices" {
        "meters"
    } else {
        place
    };
    OF_A_METER
        .iter()
        .any(|(name, keys)| *name == place && keys.contains(&key))
}

fn renamed(before: &str, now: &str) -> bool {
    NAMES.contains(&(before, now))
}

fn in_words(text: &str) -> String {
    text.replace("the account password", "the password")
        .replace("Plug", "Meter")
        .replace("plug", "meter")
}

/// Ids and submit keys are new in each run: each is called by the order in which it is first seen.
#[derive(Default)]
struct Ids(HashMap<String, usize>);

impl Ids {
    fn known(&mut self, id: &str) -> String {
        let next = self.0.len() + 1;
        format!("id-{}", self.0.entry(id.to_owned()).or_insert(next))
    }

    fn plain(&mut self, value: &Value) -> Value {
        match value {
            Value::String(text) => self.text(text).into(),
            Value::Array(list) => list.iter().map(|v| self.plain(v)).collect(),
            Value::Object(map) => {
                // A payment's sale was listed before it.
                if let (Some(Value::String(sale)), true) =
                    (map.get("sale_id"), map.contains_key("later"))
                {
                    self.text(sale);
                }
                let mut plain = Map::new();
                for (key, value) in map {
                    let value = match (key.as_str(), value) {
                        ("submit_key", _) => json!("a key"),
                        (_, value) => self.plain(value),
                    };
                    plain.insert(self.text(key), value);
                }
                plain.into()
            }
            other => other.clone(),
        }
    }

    fn text(&mut self, text: &str) -> String {
        let mut left = text;
        let mut plain = String::new();
        while let Some(at) = left
            .char_indices()
            .map(|(i, _)| i)
            .find(|i| is_id(left, *i))
        {
            plain += &left[..at];
            plain += &self.known(&left[at..at + 36]);
            left = &left[at + 36..];
        }
        plain + left
    }
}

fn is_id(text: &str, at: usize) -> bool {
    text.get(at..at + 36)
        .is_some_and(|id| laravel::str::Uuid::parse_str(id).is_ok())
}

/// Every page of the owner and the answers of the API, each by its name here.
async fn figures(floor: &Floor<'_>, past: &past::Past<'_>) -> Value {
    let p = &floor.p;
    let mut ids = Ids::default();
    let mut all = Map::new();
    for (name, path) in past.pages() {
        let page = floor.app.get(&path).acting_as(&p.owner).await;
        page.assert_ok();
        let page = page.assert_inertia();
        let props = Value::Object(page.page().props.clone());
        let props = queues::before(&name, props);
        all.insert(name, ids.plain(&props));
    }
    for (name, path) in past.answers() {
        let answer = floor.app.get(&path).acting_as(&p.owner).await;
        answer.assert_ok();
        all.insert(name, ids.plain(&answer.json()));
    }
    all.into()
}
