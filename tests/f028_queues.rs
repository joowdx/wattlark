//! 028 US1: the owner's queues and their steps on the page Queues, what is refused, and what the
//! change history says and checks of them.

use crate::f028_setup;

use app::models::{ChainStatus, OwnQueue};
use app::services::{QueueNews, queue_counts};
use f028_setup::f003::ledger::run;
use f028_setup::f010;
use f028_setup::f014::Kit;
use f028_setup::f024::{history, owner_page, says};
use f028_setup::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The form of `queue` as the page has it.
fn form(queue: &Value, revision: i64) -> Value {
    let steps = queue["steps"].as_array().unwrap().iter();
    let steps: Vec<_> = steps
        .map(|step| json!({ "id": step["id"], "name": step["name"] }))
        .collect();
    json!({ "name": queue["name"], "steps": steps, "removed": [], "revision": revision })
}

/// The first queue of the shop as its form.
async fn first(app: &Application, kit: &Kit) -> Value {
    let (queues, revision) = on_page(app, kit).await;
    form(&queues[0], revision)
}

async fn save(app: &Application, kit: &Kit, body: Value) -> laravel::inertia::AssertablePage {
    let url = format!("/queues/{}", kit.pos.shop.id);
    sent(app, kit, "PATCH", &url, body).await
}

#[laravel::test]
async fn f028_as1_1_a_shop_starts_with_services_and_its_steps(app: Application) {
    let kit = f010::kit().await;
    let (queues, _) = on_page(&app, &kit).await;
    assert_eq!(queues.len(), 1);
    assert_eq!(queues[0]["name"], "Services");
    assert_eq!(queues[0]["original"], true);
    assert_eq!(names(&queues[0]["steps"]), ["To do", "In progress"]);
    assert_eq!(queues[0]["orders"], 0);
}

#[laravel::test]
async fn f028_as1_2_a_queue_gets_another_name(app: Application) {
    let kit = f010::kit().await;
    let mut body = first(&app, &kit).await;
    body["name"] = json!("  Shoes ");
    let page = save(&app, &kit, body).await;
    assert_saved(&page);
    assert_eq!(names(page.prop("queues").unwrap()), ["Shoes"]);
    let said = json!(history(&app, &kit).await).to_string();
    assert!(
        said.contains("Queue Services is now called Shoes"),
        "{said}"
    );
    f014::assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as1_3_steps_are_added_renamed_moved_and_removed(app: Application) {
    let kit = f010::kit().await;
    let mut body = first(&app, &kit).await;
    let steps = body["steps"].as_array_mut().unwrap();
    steps[1]["name"] = json!("Cleaning");
    steps.push(json!({ "id": null, "name": "Drying" }));
    assert_saved(&save(&app, &kit, body).await);

    let mut body = first(&app, &kit).await;
    let steps = body["steps"].as_array_mut().unwrap();
    steps.swap(1, 2);
    let page = save(&app, &kit, body).await;
    assert_saved(&page);
    let queues = page.prop("queues").unwrap();
    assert_eq!(names(&queues[0]["steps"]), ["To do", "Drying", "Cleaning"]);

    let mut body = first(&app, &kit).await;
    let steps = body["steps"].as_array_mut().unwrap();
    let gone = steps.pop().unwrap();
    let before = steps[1]["id"].clone();
    body["removed"] = json!([{ "id": gone["id"], "orders": 0 }]);
    let page = save(&app, &kit, body).await;
    assert_saved(&page);
    assert_eq!(
        names(&page.prop("queues").unwrap()[0]["steps"]),
        ["To do", "Drying"]
    );

    let all = OwnQueue::all_of(kit.pos.shop.id).await.unwrap();
    let kept = all[0].steps.iter().find(|s| s.name == "Cleaning").unwrap();
    assert_eq!(json!(kept.before_id), before);
    let said = json!(history(&app, &kit).await).to_string();
    for words in [
        "Queue Services: step In progress is now called Cleaning; step Drying added",
        "Queue Services: the steps are now To do, Drying, Cleaning",
        "Queue Services: step Cleaning removed",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    f014::assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as1_4_the_first_step_can_only_be_renamed(app: Application) {
    let kit = f010::kit().await;
    let mut swapped = first(&app, &kit).await;
    swapped["steps"].as_array_mut().unwrap().swap(0, 1);
    let mut gone = first(&app, &kit).await;
    let id = gone["steps"].as_array_mut().unwrap().remove(0)["id"].clone();
    gone["removed"] = json!([{ "id": id, "orders": 0 }]);
    for body in [swapped, gone] {
        let page = save(&app, &kit, body).await;
        let said = says(&page, "steps");
        assert_eq!(said.as_deref(), Some("The first step stays first."));
    }
    let mut body = first(&app, &kit).await;
    body["steps"][0]["name"] = json!("Waiting");
    let page = save(&app, &kit, body).await;
    assert_saved(&page);
    let steps = names(&page.prop("queues").unwrap()[0]["steps"]);
    assert_eq!(steps, ["Waiting", "In progress"]);
}

#[laravel::test]
async fn f028_as1_4_a_step_that_is_not_named_or_not_its_own_is_refused(app: Application) {
    let kit = f010::kit().await;
    let mut left_out = first(&app, &kit).await;
    left_out["steps"].as_array_mut().unwrap().pop();
    let mut strange = first(&app, &kit).await;
    let other = kit.pos.other_shop.id;
    let steps = strange["steps"].as_array_mut().unwrap();
    steps.push(json!({ "id": other, "name": "Drying" }));
    for body in [left_out, strange] {
        let page = save(&app, &kit, body).await;
        let said = says(&page, "steps");
        assert_eq!(
            said.as_deref(),
            Some("These are not the steps of this queue.")
        );
    }
}

#[laravel::test]
async fn f028_as1_5_a_queue_is_added_and_the_tabs_are_put_in_order(app: Application) {
    let kit = f010::kit().await;
    let steps = json!([{ "name": "To do" }, { "name": "Cleaning" }]);
    let body = json!({ "name": "Shoes", "steps": steps });
    let page = sent(&app, &kit, "POST", &kit.pos.path("/queues"), body).await;
    assert_saved(&page);
    let queues = page.prop("queues").unwrap().clone();
    assert_eq!(names(&queues), ["Services", "Shoes"]);
    assert_eq!(names(&queues[1]["steps"]), ["To do", "Cleaning"]);
    assert_eq!(queues[1]["original"], false);
    assert_eq!(queues[1]["has_services"], false);

    let order = kit.pos.path("/queues/order");
    let ids = json!({ "queues": [queues[1]["id"], queues[0]["id"]] });
    let page = sent(&app, &kit, "PUT", &order, ids).await;
    assert_saved(&page);
    assert_eq!(names(page.prop("queues").unwrap()), ["Shoes", "Services"]);
    for ids in [
        json!([queues[1]["id"]]),
        json!([queues[1]["id"], queues[1]["id"]]),
    ] {
        let page = sent(&app, &kit, "PUT", &order, json!({ "queues": ids })).await;
        assert_eq!(says(&page, "_code").as_deref(), Some("setup_changed"));
    }
    let said = json!(history(&app, &kit).await).to_string();
    assert!(
        said.contains("Queue Shoes added: To do, Cleaning"),
        "{said}"
    );
    assert!(
        said.contains("Order of the queues: Shoes, Services"),
        "{said}"
    );
    f014::assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as1_6_a_name_that_does_not_fit_is_refused_beside_it(app: Application) {
    let kit = f010::kit().await;
    queue(&kit, "Shoes", &["To do"]).await;
    let long = "x".repeat(21);
    let names = [
        ("", "Type a name."),
        ("   ", "Type a name."),
        (long.as_str(), "Keep the name to 20 characters."),
        ("shoes", "There is a queue shoes already."),
        ("LAUNDRY", "There is a queue LAUNDRY already."),
    ];
    for (name, message) in names {
        let mut body = first(&app, &kit).await;
        body["name"] = json!(name);
        let page = save(&app, &kit, body).await;
        assert_eq!(says(&page, "name").as_deref(), Some(message), "{name}");
    }
    let steps = [
        ("", "Type a name."),
        (long.as_str(), "Keep the name to 20 characters."),
        ("to do", "There is a step to do already."),
        ("Ready", "There is a step Ready already."),
        ("released", "There is a step released already."),
    ];
    for (name, message) in steps {
        let mut body = first(&app, &kit).await;
        body["steps"][1]["name"] = json!(name);
        let page = save(&app, &kit, body).await;
        assert_eq!(
            says(&page, "steps.1.name").as_deref(),
            Some(message),
            "{name}"
        );
    }
    let mut body = first(&app, &kit).await;
    let more = (1..=5).map(|n| json!({ "name": format!("Step {n}") }));
    body["steps"].as_array_mut().unwrap().extend(more);
    let page = save(&app, &kit, body).await;
    let said = says(&page, "steps");
    assert_eq!(
        said.as_deref(),
        Some("A queue can have up to 5 steps after the first.")
    );
}

#[laravel::test]
async fn f028_as1_5_a_shop_can_have_twenty_queues(app: Application) {
    let kit = f010::kit().await;
    for n in 2..=20 {
        queue(&kit, &format!("Queue {n}"), &["To do"]).await;
    }
    let body = json!({ "name": "One more", "steps": [{ "name": "To do" }] });
    let page = sent(&app, &kit, "POST", &kit.pos.path("/queues"), body).await;
    let said = says(&page, "name");
    assert_eq!(said.as_deref(), Some("A shop can have up to 20 queues."));
}

#[laravel::test]
async fn f028_as1_2_an_old_page_is_told_what_changed_meanwhile(app: Application) {
    let kit = f010::kit().await;
    let old = first(&app, &kit).await;
    queue(&kit, "Shoes", &["To do"]).await;
    let mut body = old.clone();
    body["name"] = json!("Bags");
    let page = save(&app, &kit, body).await;
    assert_eq!(says(&page, "_code").as_deref(), Some("setup_changed"));
    assert!(says(&page, "revision").is_some());
    assert_eq!(names(page.prop("queues").unwrap()), ["Services", "Shoes"]);
}

#[laravel::test]
async fn f028_as5_3_a_queue_goes_when_no_service_goes_to_it(app: Application) {
    let kit = f010::kit().await;
    let shoes = queue(&kit, "Shoes", &["To do"]).await;
    goes_to(&kit, &kit.service, Some(shoes.id)).await;
    let url = format!("/queues/{}", shoes.id);
    let page = sent(&app, &kit, "DELETE", &url, json!({})).await;
    assert_eq!(says(&page, "_code").as_deref(), Some("queue_needed"));
    let said = says(&page, "queue");
    assert_eq!(said.as_deref(), Some("Shoe cleaning goes to it."));

    goes_to(&kit, &kit.service, None).await;
    let page = sent(&app, &kit, "DELETE", &url, json!({})).await;
    assert_saved(&page);
    assert_eq!(names(page.prop("queues").unwrap()), ["Services"]);
    let said = json!(history(&app, &kit).await).to_string();
    assert!(said.contains("Queue Shoes removed"), "{said}");
    // Its name is free again.
    queue(&kit, "Shoes", &["To do"]).await;
}

#[laravel::test]
async fn f028_as5_1_a_step_with_other_orders_than_the_owner_was_told_of_stays(app: Application) {
    let kit = f010::kit().await;
    let mut body = first(&app, &kit).await;
    let gone = body["steps"].as_array_mut().unwrap().pop().unwrap();
    let counts = queue_counts::of_shop(kit.pos.shop.id).await.unwrap();
    let id = gone["id"].as_str().unwrap().parse().unwrap();
    let told = counts.at_step(id) + 2;
    body["removed"] = json!([{ "id": id, "orders": told }]);
    let page = save(&app, &kit, body).await;
    assert_eq!(says(&page, "_code").as_deref(), Some("orders_moved"));
    let said = says(&page, "removed.0.orders");
    assert_eq!(said.as_deref(), Some("No order is in In progress now."));
}

#[laravel::test]
async fn f028_as1_1_only_the_owner_sees_and_changes_queues(app: Application) {
    let kit = f010::kit().await;
    let body = first(&app, &kit).await;
    let shop = kit.pos.shop.id;
    let ana = &kit.pos.ana;
    let list = kit.pos.path("/queues");
    app.get(&list).acting_as(ana).await.assert_status(403);
    let changed = app.patch(format!("/queues/{shop}")).acting_as(ana);
    changed.json(&body).await.assert_status(403);
    let added = app.post(&list).acting_as(ana).json(&body).await;
    added.assert_status(403);
    let gone = app.delete(format!("/queues/{shop}")).acting_as(ana);
    gone.await.assert_status(403);
    for (path, body) in [
        ("/queues/order", json!({ "queues": [shop] })),
        ("/kinds/order", json!({ "kinds": ["washer"] })),
    ] {
        let sent = app.put(kit.pos.path(path)).acting_as(ana);
        sent.json(&body).await.assert_status(403);
    }
}

#[laravel::test]
async fn f028_as1_2_the_devices_hear_of_a_change_of_the_setup(app: Application) {
    let kit = f010::kit().await;
    let news = app.resolve::<QueueNews>().await;
    let (shop, before) = (kit.pos.shop.id, news.revision(kit.pos.shop.id));
    let revision = async || app::models::Shop::setup_revision(shop).await.unwrap();
    let setup = revision().await;
    queue(&kit, "Shoes", &["To do"]).await;
    assert!(news.revision(shop) > before);
    assert_ne!(revision().await, setup);
}

#[laravel::test]
async fn f028_fr036_a_change_past_the_app_is_found(app: Application) {
    let kit = f010::kit().await;
    let shop = kit.pos.shop.id;
    f014::assert_history_agrees().await;
    let shoes = queue(&kit, "Shoes", &["To do", "Cleaning"]).await;
    let _ = owner_page(&app, &kit, "/queues").await;
    f014::assert_history_agrees().await;
    let verdict = async || app::services::AuditGate::new(true).verify().await.unwrap();
    let changes = [
        (
            "queues",
            format!("id = '{shop}'"),
            "name = 'Bags'",
            "name = 'Services'",
        ),
        (
            "queues",
            format!("id = '{}'", shoes.id),
            "place = 7",
            "place = 2",
        ),
        (
            "queue_steps",
            format!("queue_id = '{}' AND place = 1", shoes.id),
            "name = 'x'",
            "name = 'Cleaning'",
        ),
        (
            "shops",
            format!("id = '{shop}'"),
            "kind_order = 'product,washer,dryer,package,service'",
            "kind_order = NULL",
        ),
    ];
    for (table, row, to, back) in changes {
        let set = |to: &str| format!("UPDATE {table} SET {to} WHERE {row}");
        run(&set(to)).await.unwrap();
        let now = verdict().await;
        assert!(!matches!(now, ChainStatus::Intact { .. }), "{table}: {to}");
        run(&set(back)).await.unwrap();
        f014::assert_history_agrees().await;
    }
}

/// The clock of the server was set back between two changes: the last one is the last in the history.
#[laravel::test]
async fn f028_fr036_the_links_say_which_change_came_last(app: Application) {
    let kit = f010::kit().await;
    let before = laravel::now();
    app.travel(2.hours());
    for name in ["Shoes", "Bags", "Rugs"] {
        let mut body = first(&app, &kit).await;
        body["name"] = json!(name);
        assert_saved(&save(&app, &kit, body).await);
        f014::assert_history_agrees().await;
        app.travel_to(before.clone());
    }
}
