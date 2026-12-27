//! 027: a rebuild of the shop's data takes along what items use, what packages leave out of it and
//! what products come in (017).

#[path = "f017_common/rebuild.rs"]
mod common;

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_uses::{WantedAmount, WantedUse};
use app::actions::item_ways::WayChanges;
use app::actions::package_parts::NewPart;
use app::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ChainStatus, ItemKind, LeftOut,
    LeftOutItem, LeftOutSet, NewAuditEntry, SoldAs, User,
};
use app::services::sales_ledger;
use app::support::{Money, now_ms};
use common::on_file::PROGRAM;
#[allow(unused_imports)]
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, count, number, older_shop, texts};
use laravel::model::{create, update};
use laravel::str::Uuid;

/// The newest set of each item, one text for each row.
const KEPT: [&str; 6] = [
    "SELECT id || item_id || from_ms || set_by FROM use_sets s WHERE from_ms =
        (SELECT max(from_ms) FROM use_sets WHERE item_id = s.item_id) ORDER BY id",
    "SELECT i.set_id || i.product_id || i.amount || ' ' || i.place || i.paused FROM use_set_items i
        JOIN use_sets s ON s.id = i.set_id WHERE s.from_ms =
        (SELECT max(from_ms) FROM use_sets WHERE item_id = s.item_id) ORDER BY i.set_id, i.place",
    "SELECT id || package_id || from_ms || set_by FROM left_out_sets s WHERE from_ms =
        (SELECT max(from_ms) FROM left_out_sets WHERE package_id = s.package_id) ORDER BY id",
    "SELECT i.set_id || i.item_id || i.product_id FROM left_out_items i
        JOIN left_out_sets s ON s.id = i.set_id WHERE s.from_ms =
        (SELECT max(from_ms) FROM left_out_sets WHERE package_id = s.package_id)
        ORDER BY i.set_id",
    "SELECT id || pack_name || pack_units FROM catalogue_items WHERE pack_name IS NOT NULL",
    "SELECT i.name || w.sold || (SELECT count(*) FROM item_prices WHERE item_id = i.id)
        FROM catalogue_items i JOIN item_ways w ON w.item_id = i.id WHERE w.sold = 'not_sold'",
];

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

/// `Starch`, which was never sold.
async fn bleach(owner: Uuid, shop: Uuid) {
    let new = NewItem {
        name: "Starch".to_owned(),
        kind: ItemKind::Product,
        price: None,
        unit: Some("ml".to_owned()),
        opening: Some(500),
        low_stock: None,
        icon: None,
        colour: None,
        asked: Default::default(),
        way: WayChanges {
            sold: Some(SoldAs::NotSold),
            one_only: None,
        },
        add_ons: None,
        uses: None,
        parts: None,
        left_out: None,
        pack: None,
    };
    let made = catalogue_items::create(owner, shop, new, now_ms()).await;
    made.unwrap();
}

/// `Clean`, a package of two washes.
async fn clean(owner: Uuid, wash: &CatalogueItem) -> CatalogueItem {
    let new = NewItem {
        name: "Clean".to_owned(),
        kind: ItemKind::Package,
        price: Some(Money(8_000)),
        unit: None,
        opening: None,
        low_stock: None,
        icon: None,
        colour: None,
        asked: Default::default(),
        way: Default::default(),
        add_ons: None,
        uses: None,
        parts: Some(vec![NewPart {
            name: None,
            quantity: 2,
            items: vec![wash.id],
            usual: wash.id,
        }]),
        left_out: None,
        pack: None,
    };
    let made = catalogue_items::create(owner, wash.shop_id, new, now_ms()).await;
    made.unwrap()
}

async fn leaves_out(owner: Uuid, package: &CatalogueItem, part: Uuid, product: Uuid) {
    let set = create!(LeftOutSet {
        shop_id: package.shop_id,
        package_id: package.id,
        from_ms: now_ms(),
        set_by: owner,
    });
    let set = set.await.unwrap();
    let out = create!(LeftOutItem {
        set_id: set.id,
        item_id: part,
        product_id: product,
        shop_id: package.shop_id,
    });
    out.await.unwrap();
    let stored = LeftOut::present([package.id]).await.unwrap();
    let entry = AuditEntry::append(NewAuditEntry {
        actor: Some(owner),
        shop: Some(package.shop_id),
        entity: AuditEntity::Item,
        entity_id: package.id,
        action: AuditAction::Update,
        data: sales_ledger::left_out_set_data(&stored[&package.id]),
    });
    entry.await.unwrap();
}

/// The wash uses two sachets, one at first; `Clean` leaves them out; and a sachet comes in a box.
async fn set_up(shop: &Computer) {
    let app = shop.app();
    app.scope(async || {
        let owner = User::query().filter(User::username.eq("owner".to_owned()));
        let owner = owner.first_or_fail().await.unwrap().id;
        let (wash, sachet) = (item("Wash").await, item("Detergent sachet").await);
        for amount in [1, 2] {
            let uses = ItemChanges {
                uses: Some(vec![WantedUse {
                    product: Some(sachet.id),
                    amount: WantedAmount::Same(Some(amount)),
                }]),
                ..ItemChanges::default()
            };
            let saved = catalogue_items::update(owner, &wash, uses, now_ms()).await;
            saved.unwrap();
        }
        bleach(owner, wash.shop_id).await;
        let clean = clean(owner, &wash).await;
        leaves_out(owner, &clean, wash.id, sachet.id).await;
        let boxed = update!(CatalogueItem::query().filter(CatalogueItem::id.eq(sachet.id)) {
            pack_name: Some("box".to_owned()),
            pack_units: Some(24),
        });
        boxed.await.unwrap();
    })
    .await;
}

async fn assert_checked(shop: &Computer) {
    let app = shop.app();
    let gate = app::services::AuditGate::new(true);
    let verdict = app.scope(async || gate.verify().await.unwrap()).await;
    assert!(matches!(verdict, ChainStatus::Intact { .. }), "{verdict:?}");
}

async fn kept(shop: &Computer) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for sql in KEPT {
        rows.push(texts(&shop.database(), sql).await);
    }
    rows
}

#[tokio::test(flavor = "multi_thread")]
async fn f027_a_rebuild_keeps_what_items_use_now() {
    let shop = busy_shop().await;
    set_up(&shop).await;
    let before = kept(&shop).await;
    assert!(before.iter().all(|rows| rows.len() == 1), "{before:?}");
    assert_eq!(count(&shop.database(), "use_sets").await, 2);
    assert_checked(&shop).await;
    rebuild(&shop);

    assert_eq!(kept(&shop).await, before);
    assert_eq!(count(&shop.database(), "use_sets").await, 1, "the last one");
    let boxed = "SELECT count(*) FROM audit_log WHERE action = 'carry_over'
        AND json_extract(data, '$.pack.name') = 'box' AND json_extract(data, '$.pack.units') = 24";
    assert_eq!(number(&shop.database(), boxed).await, 1);
    assert_checked(&shop).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f027_a_file_from_before_uses_is_read() {
    let shop = older_shop().await;
    rebuild(&shop);
    assert_eq!(kept(&shop).await, vec![Vec::<String>::new(); 6]);
    assert_checked(&shop).await;
}
