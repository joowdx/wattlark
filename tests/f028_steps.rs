//! 028 US3: single items go through the steps of the owner's queues, from the tablet and the web.

use crate::f028_orders;

use app::models::{QueueEntry, QueueStep};
use app::services::order_replay::Stage;
use f028_orders::f014::*;
use f028_orders::f021::f018::f014::f013::{
    SECOND_TOKEN, ask_from, only, second_tablet, send_from, sign_in_on,
};
use f028_orders::f021::{asking, with_photos_of};
use f028_orders::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn f028_as3_1_the_page_has_the_queues_with_and_without_services(app: Application) {
    let o = Orders::on(&app).await;
    let page = o.page().await;
    let queues = page.prop("queues").unwrap().as_array().unwrap().clone();
    let names: Vec<_> = queues.iter().map(|q| q["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Services", "Shoes", "Ironing"]);
    assert!(queues.iter().all(|q| q["has_services"] == false));
    assert_eq!(queues[1]["steps"][1]["name"], "Cleaning");

    o.sold(1, &[o.pairs(1)]).await;
    let row = o.row("orders", 1).await.unwrap();
    assert_eq!(row["queues"][0]["queue_id"], json!(o.shoes.queue.id));
    assert_eq!(row["queues"][0]["step"], json!(at(&o.shoes, "To do")));
    let tab = format!("queue?in={}", o.shoes.queue.id);
    owner_page(&app, o.kit(), &tab)
        .await
        .assert_inertia()
        .has_count("orders", 1);
}

#[laravel::test]
async fn f028_as3_2_an_item_goes_through_every_step_of_its_queue(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(1)]).await;
    let ways = [
        ("To do", "Cleaning", "Order 1: Shoe cleaning is in Cleaning"),
        ("Cleaning", "Drying", "Order 1: Shoe cleaning is in Drying"),
        ("Drying", "Ready", "Order 1: Shoe cleaning is ready"),
    ];
    for (from, to, says) in ways {
        let page = o.owner(1, &[goes(&o.shoes, from, to, &[item(1, 1)])]).await;
        page.flash("step.text", says);
        assert_eq!(o.steps_in(&o.shoes, 1).await, [to]);
        app.travel(1.minutes());
    }
    assert_eq!(stage(1).await, Stage::Ready);

    o.sold(2, &[o.irons(1)]).await;
    o.marked(2, &[goes(&o.ironing, "To iron", "Ready", &[item(1, 1)])])
        .await;
    assert_eq!(stage(2).await, Stage::Ready, "a queue with one step");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as3_3_an_undo_brings_one_item_to_the_step_before(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(3)]).await;
    let all = [item(1, 1), item(1, 2), item(1, 3)];
    o.marked(1, &[goes(&o.shoes, "To do", "Cleaning", &all)])
        .await;
    let dried = [goes(&o.shoes, "Cleaning", "Drying", &all)];
    let dried = o.marked(1, &dried).await;
    o.marked(1, &[undo(dried, Some(&[item(1, 2)]))]).await;
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["Drying", "Cleaning", "Drying"]);

    let entries: Vec<QueueEntry> = order(1).await.entries;
    let names: Vec<_> = entries.iter().map(|e| e.step_name.as_deref()).collect();
    assert_eq!(names[..2], [Some("Cleaning"), Some("Drying")]);
    assert!(entries.iter().all(|e| e.user_id == o.kit().pos.ana.id));
    assert_eq!(entries.last().unwrap().step, QueueStep::Undo);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as3_4_one_order_has_a_step_in_each_queue(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.washes(1), o.pairs(1), o.irons(1)]).await;
    let washer = o.kit().pos.washer.id;
    o.marked(1, &[put_in("washer", 1, washer)]).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Cleaning", &[item(2, 1)])])
        .await;
    let row = o.row("orders", 1).await.unwrap();
    assert_eq!(row["laundry"]["stage"], "washing");
    let queues = row["queues"].as_array().unwrap();
    let steps: Vec<_> = queues.iter().map(|q| q["step"].clone()).collect();
    let cleaning = json!(at(&o.shoes, "Cleaning"));
    assert_eq!(steps, [cleaning, json!(at(&o.ironing, "To iron"))]);
    assert_eq!(o.page().await.prop("orders").unwrap()[1], Value::Null);
}

#[laravel::test]
async fn f028_as3_5_one_or_all_of_those_in_a_step_go_on(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(3)]).await;
    o.asked(1, &[goes(&o.shoes, "To do", "Cleaning", &[item(1, 2)])])
        .await;
    let steps = o.steps_in(&o.shoes, 1).await;
    assert_eq!(steps, ["To do", "Cleaning", "To do"]);
    let rest = [item(1, 1), item(1, 3)];
    o.asked(1, &[goes(&o.shoes, "To do", "Cleaning", &rest)])
        .await;
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["Cleaning"; 3]);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as3_6_only_the_photos_of_what_went_on_are_locked(app: Application) {
    let o = Orders::on(&app).await;
    let mut pairs = o.pairs(2);
    pairs["asks_photo"] = json!("optional");
    let pairs = with_photos_of(pairs, 1, &[(b"one", 1_000)]);
    let sale = o.sold(1, &[pairs]).await;
    let open = async || o.row("orders", 1).await.unwrap()["items"][0]["open_pieces"].clone();
    assert_eq!(open().await, json!([1, 2]));
    o.marked(1, &[goes(&o.shoes, "To do", "Cleaning", &[item(1, 1)])])
        .await;
    assert_eq!(open().await, json!([2]));
    let adds = |piece: i64| {
        let photo = f028_orders::f021::fingerprint(format!("more {piece}").as_bytes());
        json!({
            "order": { "key": key(sale) }, "line": 1, "piece": piece,
            "adds": { "sha256": photo, "before_ms": 0 },
        })
    };
    refused(&app, o.token(), "photos", adds(1), "photos_locked").await;
    stored(&app, o.token(), "photos", adds(2)).await;
}

#[laravel::test]
async fn f028_as3_7_a_mark_that_waited_is_kept_and_counts_once(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(2)]).await;
    let one = [goes(&o.shoes, "To do", "Cleaning", &[item(1, 1)])];
    o.marked(1, &one).await;
    // The other tablet marked the same item without a connection.
    o.marked(1, &one).await;
    assert_eq!(effects(1).await, (1, 1));
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["Cleaning", "To do"]);
    // And this one another item: both count.
    let other = [goes(&o.shoes, "To do", "Cleaning", &[item(1, 2)])];
    o.marked(1, &other).await;
    assert_eq!(effects(1).await, (2, 1));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_as3_7_two_tablets_at_once_only_mind_the_same_item(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(2)]).await;
    second_tablet(o.kit()).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    let before = order(1).await;
    let marks = |piece: i64| {
        let step = goes(&o.shoes, "To do", "Cleaning", &[item(1, piece)]);
        marks_now(&before, &[step])
    };
    let (seq, ms) = o.next();
    let bens = ben.record(seq, "queue", ms, marks(1));
    only(
        &ask_from(&app, SECOND_TOKEN, &ben.token, &bens).await,
        "stored",
    );
    app.travel(1.seconds());
    stored(&app, o.token(), "queue", marks(2)).await;
    let answer = refused(&app, o.token(), "queue", marks(1), "order_changed").await;
    assert_eq!(answer["order"]["number"], 1, "with the order as it is");
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["Cleaning"; 2]);
}

#[laravel::test]
async fn f028_as3_8_the_row_says_the_step_of_each_item(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(3)]).await;
    o.marked(1, &[goes(&o.shoes, "To do", "Cleaning", &[item(1, 3)])])
        .await;
    let row = o.row("orders", 1).await.unwrap();
    let part = &row["queues"][0];
    assert_eq!(part["step"], json!(at(&o.shoes, "To do")), "the lowest");
    let things = part["things"].as_array().unwrap();
    let steps: Vec<_> = things.iter().map(|t| t["step"].clone()).collect();
    let (to_do, cleaning) = (at(&o.shoes, "To do"), at(&o.shoes, "Cleaning"));
    assert_eq!(steps, [json!(to_do), json!(to_do), json!(cleaning)]);
}

#[laravel::test]
async fn f028_as3_9_an_item_says_who_marked_it_and_when(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(2)]).await;
    let mark = [goes(&o.shoes, "To do", "Cleaning", &[item(1, 2)])];
    let mark = o.marked(1, &mark).await;
    let row = o.row("orders", 1).await.unwrap();
    let thing = &row["queues"][0]["things"][1];
    let entry = order(1).await.entries.pop().unwrap();
    assert_eq!(thing["step_name"], "Cleaning");
    assert_eq!(thing["since_ms"], entry.ts_ms);
    assert_eq!(thing["by"], o.kit().pos.ana.username.as_str());
    assert_eq!(thing["undoes_next"], json!(mark));
    assert_eq!(
        row["queues"][0]["things"][0]["undoes_next"],
        Value::Null,
        "nothing was marked on it"
    );
}

#[laravel::test]
async fn f028_fr010_what_does_not_fit_is_refused(app: Application) {
    let o = Orders::on(&app).await;
    o.sold(1, &[o.pairs(2), o.washes(1)]).await;
    let one = [item(1, 1)];
    let from_later = goes(&o.shoes, "Cleaning", "Drying", &one);
    o.refused(1, &[from_later], "order_changed").await;
    let never = [
        goes(&o.shoes, "To do", "Cleaning", &[item(1, 3)]),
        goes(&o.shoes, "To do", "Cleaning", &[item(3, 1)]),
        goes(&o.shoes, "To do", "Cleaning", &[item(2, 1)]),
        goes(&o.shoes, "To do", "Cleaning", &[load("washer", 1)]),
        goes(&o.ironing, "To iron", "Ready", &one),
        goes(&o.shoes, "To do", "Cleaning", &[]),
    ];
    for step in never {
        o.refused(1, &[step], "step_not_possible").await;
    }
    let mut other = goes(&o.shoes, "To do", "Cleaning", &one);
    other["to_step_id"] = json!(at(&o.ironing, "To iron"));
    o.refused(1, &[other], "step_not_possible").await;
    assert!(order(1).await.entries.is_empty());
}

#[laravel::test]
async fn f028_fr010_the_forms_from_before_move_everything_of_services(app: Application) {
    let o = Orders::on(&app).await;
    let services = asking(
        f028_orders::f021::f018::line(&o.f.sells.shoes, 2, 25_000, &[]),
        "no",
        "no",
        true,
    );
    let sale = o.sold(1, &[services, o.irons(1)]).await;
    let old = |seq: i64, name: &str| {
        let ms = o.f.from + seq * MINUTE;
        o.f.ana.record(seq, "queue", ms, marks(sale, &[step(name)]))
    };
    let at_services = async || order(1).await.now.queues[0].things.clone();
    for name in ["started", "finished"] {
        let (seq, _) = o.next();
        assert_eq!(outcomes(&app, &[old(seq, name)]).await, ["stored"]);
        let things = at_services().await;
        let last = order(1).await.entries.pop().unwrap().id;
        assert!(things.iter().all(|t| t.by == Some(last)), "{name}");
    }
    assert_eq!(o.steps_in(&o.ironing, 1).await, ["To iron"], "not that one");
    assert_history_agrees().await;
}

#[laravel::test]
async fn f028_fr010_ben_and_ana_mark_offline_and_nothing_is_lost(app: Application) {
    let o = Orders::on(&app).await;
    let sale = o.sold(1, &[o.pairs(2)]).await;
    second_tablet(o.kit()).await;
    let ben = sign_in_on(&app, SECOND_TOKEN, "ben").await;
    let id = order(1).await.order.id;
    let steps = [goes(&o.shoes, "To do", "Cleaning", &[item(1, 1)])];
    let data = json!({ "order": { "id": id }, "steps": steps });
    let mut of_ben = ben.record(1_001, "queue", o.f.from + 30 * MINUTE, data);
    of_ben["time_certain"] = json!(false);
    only(&send_from(&app, SECOND_TOKEN, &[of_ben]).await, "stored");
    let both = [goes(
        &o.shoes,
        "To do",
        "Cleaning",
        &[item(1, 1), item(1, 2)],
    )];
    let (seq, ms) = o.next();
    let of_ana = o.f.ana.record(seq, "queue", ms, marks(sale, &both));
    assert_eq!(outcomes(&app, &[of_ana]).await, ["stored"]);
    assert_eq!(o.steps_in(&o.shoes, 1).await, ["Cleaning"; 2]);
    assert_eq!(order(1).await.entries.len(), 2);
}

#[laravel::test]
async fn f028_fr010_a_late_mark_on_a_voided_add_on_is_kept(app: Application) {
    let o = Orders::on(&app).await;
    let ironing = &o.f.sells.ironing;
    o.offers(&[ironing]).await;
    let sold = o.sold(1, &[o.washes(1)]).await;
    let added = o.adds(sold, ironing, Some(&o.ironing)).await;
    assert_eq!(o.steps_in(&o.ironing, 1).await, ["To iron"]);
    app.travel(1.hours());
    o.voids(&added).await;
    let ironed = [goes(&o.ironing, "To iron", "Ready", &[item(1, 1)])];
    o.refused(1, &ironed, "step_not_possible").await;
    let mark = o.marked(1, &ironed).await;
    assert_eq!(effects(1).await, (0, 1));
    assert_eq!(order(1).await.things_of(mark).len(), 1);
    // The tablet gives it back too: it is in no queue any more, and the wash stays.
    let release = o.marked(1, &[release(&[item(1, 1)])]).await;
    assert_eq!(effects(1).await, (0, 2));
    assert_eq!(order(1).await.things_of(release).len(), 1);
    assert_eq!(o.left(1).await, 1);
    // What the order never had is not kept.
    assert_ne!(
        o.waited(1, &[goes(&o.ironing, "To iron", "Ready", &[item(1, 2)])])
            .await,
        "stored"
    );
    assert_history_agrees().await;
}
