//! 021 T013: a rebuild of the shop's data takes along what each item asks for, and leaves the
//! photos of services in the copy (017).

#[path = "f017_common/rebuild.rs"]
mod common;

use std::fs;

use app::actions::rebuild::carried::LEFT_OUT;
use app::models::{AskedFor, CatalogueItem, ItemKind};
use common::on_file::PROGRAM;
use common::tablet::f013 as f013_common;
use common::{Computer, busy_shop, count, files, older_shop, run, texts};

const SETTINGS: &str = "SELECT name || ' ' || asks_photo || ' ' || asks_name || ' ' || tracked
    FROM catalogue_items ORDER BY shop_id, name";
const TOLD: &str = "SELECT data ->> 'name' || ' ' || (data ->> 'asks_photo') || ' '
        || (data ->> 'asks_name') || ' ' || (data ->> 'tracked')
    FROM audit_log WHERE entity = 'item' AND data ->> 'name' IS NOT NULL
    ORDER BY shop_id, data ->> 'name'";
/// One photo whose file arrived, on the first line of an order, and the change that took it out.
const PHOTO: &str = "INSERT INTO service_photos
        SELECT 'a-photo', shop_id, sale_id, id, NULL, 1, 1, printf('%064d', 0), 0, NULL
        FROM sale_lines WHERE sale_id IN (SELECT sale_id FROM orders) LIMIT 1;
    INSERT INTO service_photo_changes
        SELECT 'a-change', p.shop_id, o.id, p.sale_id, p.sale_line_id, NULL, 1, 'removed', p.id,
               (SELECT id FROM users LIMIT 1), NULL, 5, 5, 1, 'a-key-of-a-change'
        FROM service_photos p JOIN orders o ON o.sale_id = p.sale_id;
    INSERT INTO service_photo_files
        SELECT id, shop_id, 5, 5, 1, NULL FROM service_photos;";

fn rebuild(shop: &Computer) -> String {
    let mut command = shop.command(PROGRAM);
    let out = command.args(["wattlark:rebuild", "--yes"]).output();
    let out = out.unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    String::from_utf8(out.stdout).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn f021_a_rebuild_keeps_what_an_item_asks_for() {
    let shop = busy_shop().await;
    let choose = "UPDATE catalogue_items SET asks_name = 'no' WHERE name = 'Wash';
        INSERT INTO catalogue_items (id, shop_id, name, kind, icon, colour, created_ms,
                                     asks_photo, asks_name, tracked)
        SELECT '01a2aa56-0000-7000-8000-000000000021', shop_id, 'Ironing', 'service',
               'Footprints', 3, 1, 'required', 'optional', 1
        FROM catalogue_items WHERE name = 'Wash';";
    run(&shop.database(), choose).await;
    let before = texts(&shop.database(), SETTINGS).await;
    assert!(before.contains(&"Wash no no 0".to_owned()), "{before:?}");
    assert!(before.contains(&"Ironing required optional 1".to_owned()));
    rebuild(&shop);
    assert_eq!(texts(&shop.database(), SETTINGS).await, before);
    assert_eq!(texts(&shop.database(), TOLD).await, before);
}

#[tokio::test(flavor = "multi_thread")]
async fn f021_items_from_before_the_settings_start_as_new_ones_do() {
    let shop = older_shop().await;
    assert!(count(&shop.database(), "order_names").await > 0);
    rebuild(&shop);
    let app = shop.app();
    let items = app.scope(async || CatalogueItem::query().get().await.unwrap());
    let items = items.await;
    assert!(items.iter().any(|item| item.kind == ItemKind::Washer));
    assert!(items.iter().any(|item| item.kind == ItemKind::Product));
    for item in items {
        let has = AskedFor {
            photo: item.asks_photo,
            name: item.asks_name,
            tracked: item.tracked,
            queue: None,
        };
        assert_eq!(has, AskedFor::start(item.kind), "{}", item.name);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn f021_photos_of_services_are_in_the_copy_only() {
    let changes = "service_photo_changes";
    for table in [
        "service_photos",
        changes,
        "service_photo_files",
        "sale_names",
    ] {
        assert!(LEFT_OUT.contains(&table), "{table}");
    }
    let shop = busy_shop().await;
    run(&shop.database(), PHOTO).await;
    let photos = shop.data().join("service-photos");
    fs::create_dir_all(photos.join("a-shop")).unwrap();
    for name in ["a-photo.jpg", "a-photo-small.jpg"] {
        fs::write(photos.join("a-shop").join(name), "photo").unwrap();
    }
    let before = files(&photos);
    let drafts = photos.join("drafts/a-shop");
    fs::create_dir_all(&drafts).unwrap();
    fs::write(drafts.join("a-draft.jpg"), "photo").unwrap();
    let said = rebuild(&shop);

    assert!(files(&photos).is_empty());
    let mut copies = fs::read_dir(shop.data()).unwrap().map(|e| e.unwrap());
    let copy = copies.find(|e| {
        e.file_name()
            .to_str()
            .unwrap()
            .starts_with("before-rebuild-")
    });
    let copy = copy.unwrap().path();
    assert_eq!(files(&copy.join("service-photos")), before);
    let copy = copy.join("wattlark.db");
    for table in ["service_photos", changes, "service_photo_files"] {
        assert_eq!(count(&copy, table).await, 1, "{table}");
        assert_eq!(count(&shop.database(), table).await, 0, "{table}");
    }
    assert_eq!(count(&shop.database(), "sale_names").await, 0);
    assert!(
        said.contains("photos of receipts and services, readings"),
        "{said}"
    );
}
