//! 024: a rebuild of the shop's data takes along how items are sold and what they offer now, and
//! leaves what was sold in the copy (017).

#[path = "f017_common/rebuild.rs"]
mod common;

use app::actions::catalogue_items::{self, ItemChanges};
use app::actions::item_ways::WayChanges;
use app::models::{CatalogueItem, ChainStatus, SoldAs, User};
use app::support::now_ms;
use common::on_file::PROGRAM;
#[allow(unused_imports)]
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, count, older_shop, texts};

const WAYS: &str = "SELECT id || ' ' || item_id || ' ' || from_ms || ' ' || sold || ' ' || one_only
    FROM item_ways ORDER BY from_ms DESC LIMIT 1";
const OFFERED: &str = "SELECT s.id || ' ' || s.item_id || ' ' || s.from_ms || ' ' || i.place
    || ' ' || i.add_on_id FROM add_on_sets s JOIN add_on_set_items i ON i.set_id = s.id
    WHERE s.from_ms = (SELECT max(from_ms) FROM add_on_sets) ORDER BY i.place";

fn rebuild(shop: &Computer) {
    let mut command = shop.command(PROGRAM);
    let out = command.args(["wattlark:rebuild", "--yes"]).output();
    let out = out.unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
}

async fn item(name: &str) -> CatalogueItem {
    let named = CatalogueItem::query().filter(CatalogueItem::name.eq(name.to_owned()));
    named.first_or_fail().await.unwrap()
}

/// The wash offers a sachet and Folding, after a time with only one; the sachet is Add-on only.
async fn set_up(shop: &Computer) {
    let app = shop.app();
    app.scope(async || {
        let owner = User::query().filter(User::username.eq("owner".to_owned()));
        let owner = owner.first_or_fail().await.unwrap().id;
        let (wash, sachet) = (item("Wash").await, item("Detergent sachet").await);
        let dry = item("Dry").await;
        let folding = catalogue_items::create(
            owner,
            wash.shop_id,
            catalogue_items::NewItem {
                name: "Folding".to_owned(),
                kind: app::models::ItemKind::Service,
                price: Some(app::support::Money(3_000)),
                unit: None,
                opening: None,
                low_stock: None,
                icon: None,
                colour: None,
                asked: Default::default(),
                way: Default::default(),
                add_ons: None,
                uses: None,
                parts: None,
                left_out: None,
                pack: None,
            },
            now_ms(),
        );
        let folding = folding.await.unwrap();
        let save = async |item: &CatalogueItem, changes| {
            let saved = catalogue_items::update(owner, item, changes, now_ms()).await;
            saved.unwrap();
        };
        let offers = |ids: Vec<_>| ItemChanges {
            add_ons: Some(ids),
            ..ItemChanges::default()
        };
        save(&dry, offers(vec![folding.id])).await;
        save(&dry, offers(vec![])).await;
        save(&wash, offers(vec![sachet.id])).await;
        save(&wash, offers(vec![folding.id, sachet.id])).await;
        let way = |sold, one_only| ItemChanges {
            way: WayChanges { sold, one_only },
            ..ItemChanges::default()
        };
        save(&folding, way(None, Some(false))).await;
        save(&sachet, way(Some(SoldAs::AddOn), None)).await;
    })
    .await;
}

async fn assert_checked(shop: &Computer) {
    let app = shop.app();
    let gate = app::services::AuditGate::new(true);
    let verdict = app.scope(async || gate.verify().await.unwrap()).await;
    assert!(matches!(verdict, ChainStatus::Intact { .. }), "{verdict:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn f024_a_rebuild_keeps_how_items_are_sold_and_what_they_offer_now() {
    let shop = busy_shop().await;
    set_up(&shop).await;
    let before = [
        texts(&shop.database(), WAYS).await,
        texts(&shop.database(), OFFERED).await,
    ];
    assert_eq!(before[1].len(), 2);
    assert_eq!(count(&shop.database(), "add_on_sets").await, 4);
    assert_checked(&shop).await;
    rebuild(&shop);

    let after = [
        texts(&shop.database(), WAYS).await,
        texts(&shop.database(), OFFERED).await,
    ];
    assert_eq!(after, before);
    // An empty list is taken along as the present one too.
    assert_eq!(count(&shop.database(), "add_on_sets").await, 2);
    assert_eq!(count(&shop.database(), "item_ways").await, 2);
    assert_eq!(count(&shop.database(), "sale_add_ons").await, 0);
    let entries = "SELECT coalesce(json_extract(data, '$.way.id'),
            json_extract(data, '$.add_on_set.id')) AS told
        FROM audit_log WHERE action = 'carry_over' AND told IS NOT NULL ORDER BY told";
    let rows = "SELECT id FROM item_ways UNION SELECT id FROM add_on_sets ORDER BY id";
    let told = texts(&shop.database(), entries).await;
    assert_eq!(told, texts(&shop.database(), rows).await);
    assert_checked(&shop).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f024_a_file_from_before_add_ons_is_read() {
    let shop = older_shop().await;
    rebuild(&shop);
    assert_eq!(count(&shop.database(), "item_ways").await, 0);
    assert_eq!(count(&shop.database(), "add_on_sets").await, 0);
    assert_checked(&shop).await;
}
