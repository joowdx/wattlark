//! 010 US2: the price list by kind; a product's unit, opening stock and low-stock level.

use crate::f003_common;

use app::http::resources::StockRow;
use app::models::{AuditEntry, CatalogueItem, ItemKind, StockEntry, StockType};
use f003_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn named(p: &Pos, name: &str) -> Option<CatalogueItem> {
    CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(p.shop.id))
        .filter(CatalogueItem::name.eq(name.to_owned()))
        .first()
        .await
        .unwrap()
}

#[laravel::test]
async fn f010_as2_1_an_item_needs_one_of_five_kinds(app: Application) {
    let p = pos().await;
    let list = p.path("/prices");
    app.get(&list)
        .acting_as(&p.owner)
        .await
        .assert_inertia()
        .equals(
            "kinds",
            ["washer", "dryer", "package", "service", "product"],
        );

    for kind in ["", "other", "machine"] {
        app.post(&list)
            .acting_as(&p.owner)
            .from(&list)
            .form([("name", "Iron"), ("kind", kind), ("price", "20")])
            .follow_redirects()
            .await
            .assert_inertia()
            .has("errors.kind");
    }
    assert!(named(&p, "Iron").await.is_none());
}

#[laravel::test]
async fn f010_as2_2_a_new_product_opens_its_stock(app: Application) {
    let p = pos().await;
    let list = p.path("/prices");
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form([
            ("name", "Fabric conditioner"),
            ("kind", "product"),
            ("price", "15"),
            ("unit", "sachet"),
            ("opening", "24"),
        ])
        .await
        .assert_redirect_to(&list);

    let item = named(&p, "Fabric conditioner").await.unwrap();
    assert_eq!(
        (item.kind, item.unit.as_deref()),
        (ItemKind::Product, Some("sachet"))
    );
    let entries = StockEntry::query()
        .filter(StockEntry::item_id.eq(item.id))
        .get()
        .await
        .unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        (entries[0].r#type, entries[0].delta, entries[0].recorded_by),
        (StockType::Opening, 24, p.owner.id)
    );
    let audit = AuditEntry::query()
        .filter(AuditEntry::entity_id.eq(entries[0].id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (audit.entity.as_str(), audit.action.as_str()),
        ("stock", "opening")
    );

    // A product needs a unit; a service takes no unit and no stock.
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form([("name", "Bleach"), ("kind", "product"), ("price", "10")])
        .follow_redirects()
        .await
        .assert_inertia()
        .has("errors.unit");
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form([
            ("name", "Folding"),
            ("kind", "service"),
            ("price", "30"),
            ("opening", "5"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .has("errors.kind");
    assert!(named(&p, "Bleach").await.is_none());
    assert!(named(&p, "Folding").await.is_none());
}

#[laravel::test]
async fn f010_as2_3_the_kind_never_changes(app: Application) {
    let p = pos().await;
    let list = p.path("/prices");
    past_sale(&p, &p.detergent, 1_500).await;
    app.patch(format!("/items/{}", p.detergent.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("kind", "product"), ("unit", "sachet")])
        .follow_redirects()
        .await
        .assert_inertia()
        .has("errors.kind");
    let item = CatalogueItem::find(p.detergent.id).await.unwrap().unwrap();
    assert_eq!(item.kind, ItemKind::Service);

    // Sending the kind it already has is fine.
    app.patch(format!("/items/{}", p.detergent.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("kind", "service"), ("name", "Detergent scoop")])
        .await
        .assert_redirect_to(&list);
}

#[laravel::test]
async fn f010_as2_4_a_product_is_low_at_its_level(app: Application) {
    let p = pos().await;
    let list = p.path("/prices");
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form([
            ("name", "Softener"),
            ("kind", "product"),
            ("price", "12"),
            ("unit", "bottle"),
            ("opening", "6"),
            ("low_stock", "5"),
        ])
        .await
        .assert_redirect_to(&list);
    let item = named(&p, "Softener").await.unwrap();
    assert!(!item.is_low(6));
    assert!(item.is_low(5));
    assert!(item.is_low(-1));

    app.patch(format!("/items/{}", item.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("low_stock", "")])
        .await
        .assert_redirect_to(&list);
    let item = CatalogueItem::find(item.id).await.unwrap().unwrap();
    assert_eq!(item.low_stock, None);
    assert!(!item.is_low(0));
}

#[laravel::test]
async fn f010_as2_5_a_retired_product_keeps_its_stock(app: Application) {
    let p = pos().await;
    let list = p.path("/prices");
    app.post(&list)
        .acting_as(&p.owner)
        .from(&list)
        .form([
            ("name", "Starch"),
            ("kind", "product"),
            ("price", "8"),
            ("unit", "pack"),
            ("opening", "7"),
        ])
        .await
        .assert_redirect_to(&list);
    let item = named(&p, "Starch").await.unwrap();
    app.patch(format!("/items/{}", item.id))
        .acting_as(&p.owner)
        .from(&list)
        .form([("active", "0")])
        .await
        .assert_redirect_to(&list);

    assert_eq!(StockEntry::on_hand(item.id).await.unwrap(), 7);
    let on_sale = CatalogueItem::on_sale(p.shop.id).await.unwrap();
    assert!(on_sale.iter().all(|(i, _)| i.id != item.id));

    let stock = p.path("/stock");
    let page = app.get(&stock).acting_as(&p.owner).await.assert_inertia();
    let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
    let row = rows.iter().find(|r| r["item"]["name"] == "Starch").unwrap();
    assert_eq!(
        (&row["item"]["on_hand"], &row["retired"]),
        (&json!(7), &json!(true))
    );
    let active = StockRow::active(&p.shop).await.unwrap();
    assert!(active.iter().all(|r| r.id != item.id), "not in the app");

    let id = item.id.to_string();
    app.post(&stock)
        .acting_as(&p.owner)
        .from(&stock)
        .form([
            ("submit_key", "stock-0001-0001-01"),
            ("type", "write_off"),
            ("entries[0][item_id]", id.as_str()),
            ("entries[0][quantity]", "7"),
            ("entries[0][reason]", "expired"),
        ])
        .await
        .assert_redirect_to(&stock);
    let page = app.get(&stock).acting_as(&p.owner).await.assert_inertia();
    let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
    assert!(
        rows.iter().all(|r| r["item"]["name"] != "Starch"),
        "none left"
    );
}
