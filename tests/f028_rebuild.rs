//! 028: a rebuild of the shop's data takes along its queues, their steps, the queue of each service
//! and the order of the kinds (017).

use crate::f017_common::rebuild as common;

use app::actions::catalogue_items::{self, ItemChanges};
use app::actions::item_asks::AskedChanges;
use app::actions::kind_order;
use app::actions::meter_networks;
use app::actions::queue_names::NewStepName;
use app::actions::queues::{self, GoneStep, QueueForm};
use app::actions::rebuild::survey;
use app::models::{CatalogueItem, ChainStatus, ItemKind, OwnQueue, Queue, Shop, User};
use app::support::now_ms;
use common::on_file::PROGRAM;
#[allow(unused_imports)]
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, run, texts};
use laravel::str::Uuid;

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
