//! 025: a rebuild of the shop's data takes along the items with variants, their options and values,
//! and which add-ons are not for which (017).

#[path = "f017_common/rebuild.rs"]
mod common;

use app::actions::item_variants::wanted::{
    Wanted, WantedNotFor, WantedOption, WantedValue, WantedVariant,
};
use app::actions::item_variants::{self, FamilyChanges, Shared};
use app::models::{CatalogueItem, ChainStatus, User};
use app::support::now_ms;
use common::on_file::PROGRAM;
#[allow(unused_imports)]
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, count, older_shop, texts};

/// What is taken along of each table of 025, one text for each row. An item whose variants were
/// turned off leaves its values behind.
const KEPT: [&str; 6] = [
    "SELECT id || name || kind || coalesce(ended_ms, '') FROM item_families ORDER BY id",
    "SELECT id || family_id || name || place || coalesce(removed_ms, '')
        FROM item_options ORDER BY id",
    "SELECT id || option_id || name || place || coalesce(removed_ms, '')
        FROM item_option_values ORDER BY id",
    "SELECT v.item_id || v.option_id || v.value_id FROM variant_values v
        JOIN catalogue_items i ON i.id = v.item_id WHERE i.family_id IS NOT NULL
        ORDER BY v.item_id, v.option_id",
    "SELECT id || name || active || retired_with_item || coalesce(family_id, '')
        || coalesce(dropped_ms, '') FROM catalogue_items ORDER BY id",
    "SELECT n.set_id || n.add_on_id || n.value_id FROM add_on_set_not_for n
        JOIN add_on_sets s ON s.id = n.set_id
        JOIN catalogue_items i ON i.id = s.item_id AND i.family_id IS NOT NULL
        WHERE s.from_ms = (SELECT max(from_ms) FROM add_on_sets WHERE item_id = s.item_id)
        ORDER BY n.set_id, n.add_on_id, n.value_id",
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

/// One option with `values`, each with the price at its place; the item has been the first one.
fn sizes(option: &str, values: &[(&str, i64)], not_for: Option<Vec<WantedNotFor>>) -> Wanted {
    let named = values.iter().map(|(name, _)| WantedValue {
        id: None,
        name: (*name).to_owned(),
    });
    let variants = values
        .iter()
        .zip(1..)
        .map(|((_, price), place)| WantedVariant {
            values: vec![place],
            on: true,
            price_minor: Some(*price),
            opening: None,
            low_stock: None,
        });
    Wanted {
        options: vec![WantedOption {
            id: None,
            name: option.to_owned(),
            values: named.collect(),
        }],
        variants: variants.collect(),
        present: vec![Some(1)],
        not_for,
        as_stored: false,
    }
}

/// The sachet in two sizes; Dry with a heat, which offers the sachet but not on High; and an item
/// whose variants were turned off again.
async fn set_up(shop: &Computer) {
    let app = shop.app();
    app.scope(async || {
        let owner = User::query().filter(User::username.eq("owner".to_owned()));
        let owner = owner.first_or_fail().await.unwrap().id;
        let save = async |item: &CatalogueItem, changes: FamilyChanges| {
            let saved = item_variants::update(owner, item, changes, now_ms()).await;
            saved.unwrap();
        };
        let sachet = item("Detergent sachet").await;
        let two = sizes("Size", &[("Small", 1_500), ("Large", 2_500)], None);
        let varied = FamilyChanges {
            variants: Some(Some(two)),
            ..FamilyChanges::default()
        };
        save(&sachet, varied).await;

        let service = |name: &str| app::actions::catalogue_items::NewItem {
            name: name.to_owned(),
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
        };
        let create = async |name: &str| {
            let new = service(name);
            let made =
                app::actions::catalogue_items::create(owner, sachet.shop_id, new, now_ms()).await;
            made.unwrap()
        };
        let (ironing, mending) = (create("Ironing").await, create("Mending").await);
        for (item, option, values) in [
            (&ironing, "Heat", [("Low", 3_000), ("High", 4_000)]),
            (&mending, "Size", [("Small", 3_000), ("Large", 5_000)]),
        ] {
            let not_for = vec![WantedNotFor {
                add_on: sachet.id,
                option: 1,
                value: 2,
            }];
            let varied = FamilyChanges {
                shared: Shared {
                    add_ons: Some(vec![sachet.id]),
                    ..Shared::default()
                },
                variants: Some(Some(sizes(option, &values, Some(not_for)))),
                ..FamilyChanges::default()
            };
            save(item, varied).await;
        }
        let off = FamilyChanges {
            variants: Some(None),
            ..FamilyChanges::default()
        };
        save(&item("Mending, Small").await, off).await;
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
async fn f025_a_rebuild_keeps_items_with_variants_as_they_are() {
    let shop = busy_shop().await;
    set_up(&shop).await;
    let before = kept(&shop).await;
    assert_eq!(before[0].len(), 3, "one of them ended");
    assert!(before.iter().all(|rows| !rows.is_empty()), "{before:?}");
    assert_checked(&shop).await;
    rebuild(&shop);
    assert_eq!(kept(&shop).await, before);
    assert_checked(&shop).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn f025_a_file_from_before_variants_is_read() {
    let shop = older_shop().await;
    rebuild(&shop);
    assert_eq!(count(&shop.database(), "item_families").await, 0);
    let of_one = "SELECT name FROM catalogue_items WHERE family_id IS NOT NULL";
    assert!(texts(&shop.database(), of_one).await.is_empty());
    assert_checked(&shop).await;
}
