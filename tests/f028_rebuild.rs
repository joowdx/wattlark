//! 028: a rebuild of the shop's data takes along its queues, their steps, the queue of each service
//! and the order of the kinds (017).

use crate::f017_common::rebuild as common;
use crate::f026_common::old_shop;
use crate::f028_orders::f014::order;
use crate::f028_orders::{Orders, goes, item, release, undo};

use app::actions::catalogue_items::{self, ItemChanges};
use app::actions::item_asks::AskedChanges;
use app::actions::kind_order;
use app::actions::meter_networks;
use app::actions::queue_names::NewStepName;
use app::actions::queues::{self, GoneStep, QueueForm};
use app::actions::rebuild::survey;
use app::models::{CatalogueItem, ChainStatus, ItemKind, OwnQueue, Queue, Shop, User};
use app::services::order_states;
use app::support::now_ms;
use common::on_file::PROGRAM;
#[allow(unused_imports)]
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, run, texts};
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const KEPT: [&str; 5] = [
    "SELECT id || shop_id || name || place || (removed_ms IS NULL) FROM queues ORDER BY id",
    "SELECT id || queue_id || name || place || (removed_ms IS NULL) || ifnull(before_id, '')
        FROM queue_steps ORDER BY id",
    "SELECT id || queue_id FROM catalogue_items WHERE queue_id IS NOT NULL ORDER BY id",
    "SELECT id || kind_order FROM shops WHERE kind_order IS NOT NULL",
    "SELECT id || meter_networks FROM shops WHERE meter_networks IS NOT NULL",
];

fn form(name: &str, steps: &[(Option<Uuid>, &str)]) -> QueueForm {
    let steps = steps.iter().map(|(id, name)| NewStepName {
        id: *id,
        name: (*name).to_owned(),
    });
    QueueForm {
        name: name.to_owned(),
        steps: steps.collect(),
    }
}

/// The first queue is called Bags and lost In progress; there is a queue with the name that it had,
/// and one that was removed.
async fn set_up() {
    let owner = User::query().filter(User::username.eq("owner".to_owned()));
    let owner = owner.first_or_fail().await.unwrap().id;
    let soap = CatalogueItem::query().filter(CatalogueItem::kind.eq(ItemKind::Service));
    let service = soap.first_or_fail().await.unwrap();
    let shop = Shop::find_or_fail(service.shop_id).await.unwrap();
    let first = OwnQueue::find(shop.id, shop.id).await.unwrap();
    let steps = [(Some(first.steps[0].id), "Waiting"), (None, "Folding")];
    let gone = GoneStep {
        id: first.steps[1].id,
        orders: app::services::queue_counts::of_shop(shop.id)
            .await
            .unwrap()
            .at_step(first.steps[1].id),
    };
    let revision = Shop::setup_revision(shop.id).await.unwrap();
    let bags = form("Bags", &steps);
    queues::change(owner, &first.queue, &bags, &[gone], revision)
        .await
        .unwrap();
    let add = async |name| -> Queue {
        let form = form(name, &[(None, "To do"), (None, "Cleaning")]);
        queues::add(owner, &shop, &form).await.unwrap()
    };
    let services = add("Services").await;
    let gone = add("Shoes").await;
    queues::remove(owner, &gone).await.unwrap();
    queues::order(owner, &shop, &[services.id, shop.id])
        .await
        .unwrap();
    let asked = AskedChanges {
        queue: Some(Some(services.id)),
        ..AskedChanges::default()
    };
    let to = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    let saved = catalogue_items::update(owner, &service, to, now_ms()).await;
    saved.unwrap();
    let mut kinds = ItemKind::AT_FIRST;
    kinds.reverse();
    kind_order::save(owner, &shop, &kinds).await.unwrap();
    let networks = ["10.20.5".to_owned(), "10.20.6".to_owned()];
    meter_networks::save(owner, &shop, &networks).await.unwrap();
}

async fn kept(shop: &Computer) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for sql in KEPT {
        rows.push(texts(&shop.database(), sql).await);
    }
    rows
}

async fn assert_checked(shop: &Computer) {
    let app = shop.app();
    let gate = app::services::AuditGate::new(true);
    let verdict = app.scope(async || gate.verify().await.unwrap()).await;
    assert!(matches!(verdict, ChainStatus::Intact { .. }), "{verdict:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn f028_sc003_a_rebuild_keeps_the_queues_and_the_order_of_the_kinds() {
    let shop = busy_shop().await;
    shop.app().scope(set_up).await;
    assert_checked(&shop).await;
    let before = kept(&shop).await;
    assert!(before.iter().all(|rows| !rows.is_empty()), "{before:?}");
    let mut command = shop.command(PROGRAM);
    let out = command.args(["wattlark:rebuild", "--yes"]).output();
    let out = out.unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    assert_eq!(kept(&shop).await, before);
    assert_checked(&shop).await;
}

#[tokio::test]
async fn f028_fr015_a_partly_released_order_is_still_in_the_queue_before_a_rebuild() {
    let shop = busy_shop().await;
    let in_queue = async || {
        let read = async || survey::read(&shop.database(), now_ms()).await;
        let found = shop.app().scope(read).await.unwrap();
        found.left_out.in_queue
    };
    let before = in_queue().await;
    let some = "DROP TRIGGER queue_entries_no_update;
        UPDATE queue_entries SET leaves_some = 1 WHERE id IN (
            SELECT id FROM queue_entries e WHERE step = 'released' AND NOT EXISTS (
                SELECT 1 FROM queue_entries u WHERE u.undoes_id = e.id) LIMIT 1)";
    run(&shop.database(), some).await;
    assert_eq!(in_queue().await, before + 1);
}

/// The orders in the queue, as the summary before a rebuild counts them and as the Queue has them.
async fn counted(o: &Orders<'_>) -> (i64, i64) {
    let folder = tempfile::tempdir().unwrap();
    let copy = folder.path().join("wattlark.db");
    let to = copy.display().to_string();
    db::query!("VACUUM INTO {to}").statement().await.unwrap();
    let found = survey::read(&copy, now_ms()).await.unwrap();
    let queue = order_states::in_queue(o.kit().pos.shop.id).await.unwrap();
    (found.left_out.in_queue, queue.len() as i64)
}

/// Order `number` of three pairs of shoes that are ready.
async fn three_ready(o: &Orders<'_>, number: i64) {
    o.sold(number, &[o.pairs(3)]).await;
    let all = [1, 2, 3].map(|piece| item(1, piece));
    let ready = goes(&o.shoes, "To do", "Ready", &all);
    o.marked(number, &[ready]).await;
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f028_as4_9_the_summary_knows_what_was_taken_back(app: Application) {
    app.command("migrate --force").await.assert_successful();
    let o = Orders::on(&app).await;
    for (number, back) in (1..).zip([[0, 1, 2], [1, 2, 0], [2, 0, 1]]) {
        three_ready(&o, number).await;
        let mut made: Vec<Uuid> = Vec::new();
        for piece in 1..=3 {
            assert_eq!(counted(&o).await, (1, 1), "{back:?}: {piece} is here");
            made.push(o.marked(number, &[release(&[item(1, piece)])]).await);
        }
        assert_eq!(counted(&o).await, (0, 0), "{back:?}: all are out");
        for which in back {
            o.marked(number, &[undo(made[which], None)]).await;
            assert_eq!(counted(&o).await, (1, 1), "{back:?}: {which} is back");
        }
        o.marked(number, &[release(&[1, 2, 3].map(|piece| item(1, piece)))])
            .await;
        assert_eq!(counted(&o).await, (0, 0), "{back:?}: all are out again");
    }
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f028_fr017_the_summary_leaves_out_what_was_voided_after_a_release(app: Application) {
    app.command("migrate --force").await.assert_successful();
    let o = Orders::on(&app).await;
    for number in [1, 2] {
        three_ready(&o, number).await;
    }
    o.marked(1, &[release(&[item(1, 1)])]).await;
    assert_eq!(counted(&o).await, (2, 2));
    app.travel(1.hours());
    for number in [1, 2] {
        o.voids(&order(number).await.sale).await;
    }
    // Nothing of the second was given back, so its shoes are still in the shop.
    assert_eq!(counted(&o).await, (1, 1));
}
