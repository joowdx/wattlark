//! 011 data-model.md: a sale may have no shift, and a product has a colour. The database refuses
//! what the actions refuse.

mod f003_common;

use app::models::{
    AuditAction, AuditEntity, CatalogueItem, ChainStatus, Phone, Sale, Shift, Shop, User,
};
use app::services::{AuditGate, sales_ledger};
use f003_common::ledger::{record, run};
use laravel::str::Uuid;
use laravel::testing::prelude::*;

struct Rows {
    owner: User,
    shop: Shop,
}

async fn rows() -> Rows {
    Rows {
        owner: User::factory().create().await.unwrap(),
        shop: Shop::factory().create().await.unwrap(),
    }
}

impl Rows {
    async fn shift(&self, shop: &Shop) -> Shift {
        Shift::factory()
            .recycle(shop)
            .recycle(&self.owner)
            .create()
            .await
            .unwrap()
    }

    async fn sale(&self, shift: Option<Uuid>, phone: Option<Uuid>) -> Result<u64, String> {
        let text = |id: Option<Uuid>| id.map_or("NULL".to_owned(), |id| format!("'{id}'"));
        run(&format!(
            "INSERT INTO sales (id, shop_id, shift_id, recorded_by, ts_ms, arrived_ms, payment,
                                total_minor, submit_key, phone_id)
             VALUES ('{}', '{}', {}, '{}', 1, 1, 'cash', 100, '{}', {})",
            laravel::str::uuid7(),
            self.shop.id,
            text(shift),
            self.owner.id,
            laravel::str::random(32),
            text(phone),
        ))
        .await
    }

    async fn item(&self, kind: &str, unit: Option<&str>, colour: &str) -> Result<u64, String> {
        run(&format!(
            "INSERT INTO catalogue_items (id, shop_id, name, kind, unit, colour, created_ms)
             VALUES ('{}', '{}', '{}', '{kind}', {}, {colour}, 1)",
            laravel::str::uuid7(),
            self.shop.id,
            laravel::str::random(12),
            unit.map_or("NULL".to_owned(), |u| format!("'{u}'")),
        ))
        .await
    }
}

fn refused_with(result: Result<u64, String>, words: &str) {
    let error = result.expect_err("the database accepted it");
    assert!(error.contains(words), "{error}");
}

#[laravel::test]
async fn f011_schema_a_sale_without_a_shift_is_stored_when_none_is_open(_app: Application) {
    let r = rows().await;
    assert_eq!(r.sale(None, None).await, Ok(1));

    // Another shop's open shift does not matter, nor does a closed one here.
    let other = Shop::factory().create().await.unwrap();
    r.shift(&other).await;
    Shift::factory()
        .recycle(&r.shop)
        .recycle(&r.owner)
        .closed(r.owner.id)
        .create()
        .await
        .unwrap();
    assert_eq!(r.sale(None, None).await, Ok(1));
}

#[laravel::test]
async fn f011_schema_a_sale_without_a_shift_never_comes_from_a_phone(_app: Application) {
    let r = rows().await;
    let phone = Phone::factory().recycle(&r.shop).create().await.unwrap();
    refused_with(r.sale(None, Some(phone.id)).await, "open shift");
}

#[laravel::test]
async fn f011_schema_a_sale_without_a_shift_is_refused_while_one_is_open(_app: Application) {
    let r = rows().await;
    let shift = r.shift(&r.shop.clone()).await;
    refused_with(r.sale(None, None).await, "open shift");
    assert_eq!(r.sale(Some(shift.id), None).await, Ok(1));
}

#[laravel::test]
async fn f011_schema_a_sales_shift_is_open_and_of_its_shop(_app: Application) {
    let r = rows().await;
    let closed = Shift::factory()
        .recycle(&r.shop)
        .recycle(&r.owner)
        .closed(r.owner.id)
        .create()
        .await
        .unwrap();
    refused_with(r.sale(Some(closed.id), None).await, "open shift");

    let other = Shop::factory().create().await.unwrap();
    let theirs = r.shift(&other).await;
    assert!(r.sale(Some(theirs.id), None).await.is_err());
}

#[laravel::test]
async fn f011_schema_exactly_the_products_have_a_colour(_app: Application) {
    let r = rows().await;
    for colour in ["0", "11"] {
        assert_eq!(r.item("product", Some("sachet"), colour).await, Ok(1));
    }
    for colour in ["-1", "12", "NULL"] {
        refused_with(r.item("product", Some("sachet"), colour).await, "CHECK");
    }
    for kind in ["washer", "dryer", "service"] {
        assert_eq!(r.item(kind, None, "NULL").await, Ok(1));
        refused_with(r.item(kind, None, "3").await, "CHECK");
    }
}

#[laravel::test]
async fn f011_schema_a_products_colour_never_changes(_app: Application) {
    let r = rows().await;
    let item = CatalogueItem::factory()
        .recycle(&r.shop)
        .product("sachet")
        .create()
        .await
        .unwrap();
    let set = |colour: i64| {
        format!(
            "UPDATE catalogue_items SET colour = {colour} WHERE id = '{}'",
            item.id
        )
    };
    let now = item.colour.expect("a product has a colour");
    assert_eq!(run(&set(now)).await, Ok(1));
    refused_with(run(&set((now + 1) % 12)).await, "keeps");
}

#[laravel::test]
async fn f011_schema_the_history_check_covers_a_sale_without_a_shift(_app: Application) {
    let r = rows().await;
    let sale = Sale::factory()
        .recycle(&r.shop)
        .recycle(&r.owner)
        .no_shift()
        .create()
        .await
        .unwrap();
    assert_eq!(sale.shift_id, None);
    let data = sales_ledger::sale_data(&sale, &[]);
    assert!(data["shift_id"].is_null());
    record(
        &r.owner,
        &r.shop,
        AuditEntity::Sale,
        sale.id,
        AuditAction::Record,
        data,
    )
    .await;
    let gate = AuditGate::new(true);
    assert!(matches!(
        gate.verify().await.unwrap(),
        ChainStatus::Intact { .. }
    ));

    // Moved into a shift behind the app's back, it is caught.
    let shift = r.shift(&r.shop.clone()).await;
    run("DROP TRIGGER sales_no_update").await.unwrap();
    run(&format!("UPDATE sales SET shift_id = '{}'", shift.id))
        .await
        .unwrap();
    assert!(!matches!(
        gate.verify().await.unwrap(),
        ChainStatus::Intact { .. }
    ));
}
