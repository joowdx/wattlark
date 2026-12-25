//! 022 SC-007: what the owner reads is the same before and after plugs became meters. A shop
//! filled from fixed data at a fixed time: two weeks of readings, cycles, losses of every cause, a
//! plug that is off, one that was replaced, sales, orders and changes. The figures of every page
//! are in `fixtures/figures_before_022.json`, written by the code as it was before 022 and never
//! again; there was no export then.

mod f014_common;
#[path = "f022_common/past.rs"]
mod past;

use std::collections::HashMap;
use std::path::Path;

use f014_common::Floor;
use laravel::testing::prelude::*;
use serde_json::{Map, Value, json};

/// What 022 calls something else, as in its data-model.md "Names": before, and now. Only a whole
/// word of an address, a key or a value is compared through it.
const NAMES: [(&str, &str); 0] = [];

const FIGURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/figures_before_022.json"
);

#[laravel::test]
async fn f022_sc007_the_figures_of_every_page_are_as_before(app: Application) {
    let past = past::two_weeks(&app).await;
    let now = figures(&past.floor, &past).await;
    if !Path::new(FIGURES).exists() {
        let text = serde_json::to_string_pretty(&now).unwrap();
        std::fs::write(FIGURES, text + "\n").unwrap();
        return;
    }
    let before = renamed(&before());
    let (before, now) = (before.as_object().unwrap(), now.as_object().unwrap());
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        now.keys().collect::<Vec<_>>()
    );
    for (page, figures) in before {
        assert_same(page, figures, &now[page]);
    }
}

#[laravel::test]
async fn f022_as1_6_the_history_says_meter_and_keeps_time_person_and_details(app: Application) {
    let past = past::two_weeks(&app).await;
    let now = &figures(&past.floor, &past).await["api audit"];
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
        assert_same("details", &renamed(&was["data"]), &is["data"]);
    }
    assert_eq!(meters, 6, "five were added and one was disabled");

    let system = past.floor.app.get("/system").acting_as(&past.floor.p.owner);
    let page = system.await;
    let shown = page.assert_inertia().prop("history").unwrap().to_string();
    assert!(
        shown.contains("Meter") && !shown.contains("Plug"),
        "{shown}"
    );
}

fn before() -> Value {
    serde_json::from_str(&std::fs::read_to_string(FIGURES).unwrap()).unwrap()
}

/// Says where two answers differ, which a whole page would hide.
fn assert_same(at: &str, before: &Value, now: &Value) {
    match (before, now) {
        (Value::Object(a), Value::Object(b)) => {
            let keys = |m: &Map<String, Value>| m.keys().cloned().collect::<Vec<_>>();
            assert_eq!(keys(a), keys(b), "the keys at {at}");
            for (key, value) in a {
                assert_same(&format!("{at}.{key}"), value, &b[key]);
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "the length of {at}");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                assert_same(&format!("{at}.{i}"), a, b);
            }
        }
        _ => assert_eq!(before, now, "{at}"),
    }
}

fn new_name(word: &str) -> String {
    let now = NAMES.iter().find(|(before, _)| *before == word);
    now.map_or(word, |(_, now)| *now).to_owned()
}

fn renamed(value: &Value) -> Value {
    match value {
        Value::String(text) => new_name(text).into(),
        Value::Array(list) => list.iter().map(renamed).collect(),
        Value::Object(map) => {
            let one = |(k, v): (&String, &Value)| (new_name(k), renamed(v));
            map.iter().map(one).collect::<Map<_, _>>().into()
        }
        other => other.clone(),
    }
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
        all.insert(name, ids.plain(&props));
    }
    for (name, path) in past.answers() {
        let answer = floor.app.get(&path).acting_as(&p.owner).await;
        answer.assert_ok();
        all.insert(name, ids.plain(&answer.json()));
    }
    all.into()
}
