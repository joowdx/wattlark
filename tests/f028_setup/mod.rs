//! The owner's setup of the queues (028), over the shop of 024.
#![allow(dead_code, unused_imports)]

#[path = "../f024_common/mod.rs"]
pub mod f024;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::actions::queue_names::NewStepName;
use app::actions::queues::{self, QueueForm};
use app::models::{CatalogueItem, Queue};
use f024::f018::f014::Kit;
pub use f024::f018::{self, f014, f014::f010, f014::f010::f003};
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Another queue with the steps `names`, the first step first.
pub async fn queue(kit: &Kit, name: &str, names: &[&str]) -> Queue {
    let steps = names.iter().map(|name| NewStepName {
        id: None,
        name: (*name).to_owned(),
    });
    let form = QueueForm {
        name: name.to_owned(),
        steps: steps.collect(),
    };
    let made = queues::add(kit.pos.owner.id, &kit.pos.shop, &form).await;
    made.unwrap()
}

/// `item` goes to `queue` from now on, or to none.
pub async fn goes_to(kit: &Kit, item: &CatalogueItem, queue: Option<Uuid>) {
    let asked = AskedChanges {
        queue: Some(queue),
        ..AskedChanges::default()
    };
    let changes = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    f018::change(kit, item, changes).await;
}

/// The page after the owner sends `body` to `url`.
pub async fn sent(
    app: &Application,
    kit: &Kit,
    method: &str,
    url: &str,
    body: Value,
) -> AssertablePage {
    let request = match method {
        "POST" => app.post(url),
        "PATCH" => app.patch(url),
        "PUT" => app.put(url),
        _ => app.delete(url),
    };
    let request = request
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.path("/queues"));
    let request = request.json(&body).header("accept", "text/html");
    request.follow_redirects().await.assert_inertia()
}

pub fn assert_saved(page: &AssertablePage) {
    let errors = page.prop("errors").cloned().unwrap_or(json!({}));
    let none = errors.as_object().is_none_or(serde_json::Map::is_empty);
    assert!(none, "{errors}");
}

/// The queues on the page Queues.
pub async fn on_page(app: &Application, kit: &Kit) -> (Vec<Value>, i64) {
    let page = f024::owner_page(app, kit, "/queues").await;
    let queues = page.prop("queues").unwrap().as_array().unwrap().clone();
    (queues, page.prop("revision").unwrap().as_i64().unwrap())
}

/// The names in `of`, in their order.
pub fn names(of: &Value) -> Vec<String> {
    let rows = of.as_array().unwrap().iter();
    let name = |row: &Value| row["name"].as_str().unwrap().to_owned();
    rows.map(name).collect()
}
