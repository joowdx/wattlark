//! 018 T069: a rebuild of the shop's data takes the packages along as they are, and leaves what was
//! sold in the copy (017).

#[path = "f017_common/calls.rs"]
mod calls;
#[path = "f017_common/rebuild.rs"]
mod common;

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_asks::AskedChanges;
use app::actions::package_parts::NewPart;
use app::models::{CatalogueItem, ChainStatus, ItemKind, User};
use app::support::{Money, now_ms};
use calls::call;
use common::on_file::{self, PROGRAM};
use common::tablet::f013::{self as f013_common, Signed, key, opening, sign_in};
use common::{Computer, busy_shop, count, number, older_shop, texts};
use serde_json::{Value, json};

/// The first record number that the first tablet has not used yet.
const NEXT: i64 = 22;
/// A number that the first tablet may still give to an order.
const UNUSED: &str = "SELECT max(n.number) FROM order_numbers n
    JOIN phones p ON p.id = n.phone_id LEFT JOIN orders o ON o.number_id = n.id
    WHERE p.name = 'Counter phone' AND o.id IS NULL";
const PARTS: &str = "SELECT p.id || ' ' || p.from_ms || ' ' || p.part_no || ' ' || p.quantity
    || ' ' || ifnull(p.name, '-') || ' ' || i.item_id || ' ' || i.usual
    FROM package_parts p JOIN package_part_items i ON i.part_id = p.id";

fn rebuild(shop: &Computer) {
    let mut command = shop.command(PROGRAM);
    let out = command.args(["wattlark:rebuild", "--yes"]).output();
    let out = out.unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
}

fn part(item: &CatalogueItem, quantity: i64) -> NewPart {
    NewPart {
        name: None,
        quantity,
        items: vec![item.id],
        usual: item.id,
    }
}

async fn item(name: &str) -> CatalogueItem {
    let named = CatalogueItem::query().filter(CatalogueItem::name.eq(name.to_owned()));
    named.first_or_fail().await.unwrap()
}

/// `Clean` of a wash and two sachets, which had one sachet at first; and its present parts.
async fn with_a_package(shop: &Computer) -> (CatalogueItem, Vec<Value>) {
    let app = shop.app();
    app.scope(async || {
        let owner = User::query().filter(User::username.eq("owner".to_owned()));
        let owner = owner.first_or_fail().await.unwrap().id;
        let (wash, sachet) = (item("Wash").await, item("Detergent sachet").await);
        let new = NewItem {
            name: "Clean".to_owned(),
            kind: ItemKind::Package,
            price: Some(Money(8_000)),
            unit: None,
            opening: None,
            low_stock: None,
            icon: None,
            colour: None,
            asked: AskedChanges::default(),
            way: Default::default(),
            add_ons: None,
            uses: None,
            parts: Some(vec![part(&wash, 1), part(&sachet, 1)]),
            left_out: None,
            pack: None,
        };
        let clean = catalogue_items::create(owner, wash.shop_id, new, now_ms()).await;
        let clean = clean.unwrap();
        let more = ItemChanges {
            parts: Some(vec![part(&wash, 1), part(&sachet, 2)]),
            ..ItemChanges::default()
        };
        catalogue_items::update(owner, &clean, more, now_ms())
            .await
            .unwrap();
        let parts = vec![
            json!({ "item_id": wash.id, "quantity": 1 }),
            json!({ "item_id": sachet.id, "quantity": 2 }),
        ];
        (clean, parts)
    })
    .await
}

async fn ana_at(shop: &Computer) -> Signed {
    let app = shop.app();
    app.scope(async || sign_in(&app, "ana").await).await
}

async fn assert_checked(shop: &Computer) {
    let app = shop.app();
    let gate = app::services::AuditGate::new(true);
    let verdict = app.scope(async || gate.verify().await.unwrap()).await;
    assert!(matches!(verdict, ChainStatus::Intact { .. }), "{verdict:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn f018_a_rebuild_keeps_what_is_in_a_package_now() {
    let shop = busy_shop().await;
    let (clean, _) = with_a_package(&shop).await;
    let present = format!(
        "{PARTS} WHERE p.from_ms = (SELECT max(from_ms) FROM package_parts) ORDER BY p.part_no"
    );
    let before = texts(&shop.database(), &present).await;
    assert_eq!(before.len(), 2);
    assert_eq!(count(&shop.database(), "package_parts").await, 4);
    rebuild(&shop);

    assert_eq!(texts(&shop.database(), &present).await, before);
    assert_eq!(count(&shop.database(), "package_parts").await, 2);
    let entries = format!(
        "SELECT action FROM audit_log WHERE entity = 'item' AND entity_id = '{}'",
        clean.id
    );
    let entries = texts(&shop.database(), &entries).await;
    assert_eq!(entries, ["carry_over", "carry_over"]);
    assert_checked(&shop).await;
}

/// The tablet sold it while no server answered, and nobody knew of it when the data was rebuilt.
#[tokio::test(flavor = "multi_thread")]
async fn f018_a_late_sale_from_before_a_rebuild_fits_its_package() {
    let shop = busy_shop().await;
    let (clean, parts) = with_a_package(&shop).await;
    let ana = ana_at(&shop).await;
    let made_ms = shop.app().scope(async || now_ms()).await;
    let number = number(&shop.database(), UNUSED).await;
    let line = json!({
        "item_id": clean.id, "quantity": 1, "shown_minor": 8_000, "parts": parts,
    });
    let sale = json!({ "shift": { "key": key(NEXT) }, "order_number": number, "payment": "cash", "lines": [line] });
    let records = [
        ana.record(NEXT, "shift_open", made_ms, opening()),
        ana.record(NEXT + 1, "sale", made_ms + 1, sale),
    ];
    rebuild(&shop);
    assert_eq!(count(&shop.database(), "sales").await, 0);

    let after = shop.start(0).await;
    let body = json!({ "attended": false, "records": records });
    let (status, answer) = call(&after, "/records", None, body).await;
    assert_eq!(status, 200, "{answer}");
    let results: Vec<_> = answer["results"].as_array().unwrap().iter().collect();
    assert!(results.iter().all(|r| r["result"] == "stored"), "{answer}");
    after.stop().await;
    let sold = "SELECT item_name || ' ' || quantity FROM sale_line_parts ORDER BY part_no";
    let sold = texts(&shop.database(), sold).await;
    assert_eq!(sold, ["Wash 1", "Detergent sachet 2"]);
    assert_checked(&shop).await;

    // The copy's folder is named by the second.
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    rebuild(&shop);
    assert_eq!(count(&shop.database(), "sale_line_parts").await, 0);
    assert_eq!(count(&shop.database(), "package_parts").await, 2);
    assert_checked(&shop).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f018_a_file_from_before_packages_is_read() {
    let shop = older_shop().await;
    rebuild(&shop);
    assert_eq!(count(&shop.database(), "package_parts").await, 0);
    assert!(count(&shop.database(), "catalogue_items").await > 0);
    assert_checked(&shop).await;
}
