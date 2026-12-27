//! 025 US7: a sale that waited on a tablet while the owner changed the variants is stored as it was
//! right when it was made, and one that never was right waits for the owner.

use crate::f025_common;

use std::sync::Arc;

use app::models::{CatalogueItem, PhoneRecord, Sale, SaleLine, SoldVariant};
use app::services::clock::Clock;
use app::services::{phone_ledger, sales_ledger};
use app::support::fake::ManualClock;
use app::support::now_ms;
use f025_common::f003::ledger::{audit_catalogue, audit_stock};
use f025_common::f003::{count, last_sale};
use f025_common::f018::f014::{MINUTE, Signed, hour, key, opening, outcomes};
use f025_common::f018::{holds, in_cash, line, package, part};
use f025_common::f024::f021::asking;
use f025_common::f024::{WATER, owner_page, taken, with_add_ons};
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Ana's open shift on a tablet that sells while it has no connection.
struct Late {
    kit: Kit,
    ana: Signed,
    from: i64,
}

async fn late(app: &Application) -> Late {
    let (kit, ana, from) = hour(app).await;
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    audit_stock(&kit.pos.owner, &kit.pos.shop).await;
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    Late { kit, ana, from }
}

impl Late {
    fn sale(&self, seq: i64, made_ms: i64, lines: &[Value]) -> Value {
        let mut sale = in_cash(lines);
        sale["shift"] = json!({ "key": key(1) });
        if lines.iter().any(|line| line["tracked"] == true) {
            sale["order_number"] = json!(seq);
        }
        self.ana.record(seq, "sale", made_ms, sale)
    }

    /// Sends `sale`, which is held; what the owner reads about it.
    async fn held(&self, app: &Application, sale: Value, reason: &str) -> Value {
        let sales = count("sales").await;
        assert_eq!(outcomes(app, &[sale]).await, [reason]);
        assert_eq!(count("sales").await, sales);
        let page = owner_page(app, &self.kit, "/held").await;
        page.prop("open").unwrap()[0].clone()
    }

    async fn accepted(&self, app: &Application) {
        let records = PhoneRecord::query().filter(PhoneRecord::held_reason.is_not_null());
        let record = records.first_or_fail().await.unwrap();
        app.post(format!("/held/{}/decision", record.id))
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.path("/held"))
            .form([("outcome", "accept"), ("reason", "Asked ana")])
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("success", "Accepted. It counts from now on.");
    }
}

async fn sold() -> SaleLine {
    last_sale().await.lines().await.unwrap().remove(0)
}

async fn ledgers_agree() {
    assert!(phone_ledger::check().await.unwrap().is_none());
    assert!(sales_ledger::check().await.unwrap().is_none());
}

/// A plain item that is there since the hour began.
async fn old(l: &Late, name: &str, opening: Option<i64>) -> CatalogueItem {
    let new = app::actions::catalogue_items::NewItem {
        name: name.to_owned(),
        kind: app::models::ItemKind::Product,
        price: Some(app::support::Money(SMALL)),
        unit: Some("bottle".to_owned()),
        opening,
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
    let (owner, shop) = (l.kit.pos.owner.id, l.kit.pos.shop.id);
    let added = app::actions::catalogue_items::create(owner, shop, new, l.from).await;
    added.unwrap()
}

#[laravel::test]
async fn f025_as7_2_a_variant_is_sold_as_it_was_before_the_owner_changed_it(app: Application) {
    let l = Box::pin(late(&app)).await;
    let spray = old(&l, "Linen Spray", Some(8)).await;
    by_size(&app, &l.kit, &spray).await;
    let spray = item(&l.kit, "Linen Spray, 100 ml").await;
    let sale = l.sale(2, now_ms(), &[line(&spray, 2, SMALL, &[])]);

    let mut body = as_now(&l.kit, &spray).await;
    body["variants"]["variants"][0]["price_minor"] = json!(13_000);
    assert_saved(&put(&app, &l.kit, &spray, body).await);
    let mut body = as_now(&l.kit, &spray).await;
    body["variants"]["variants"][0]["on"] = json!(false);
    assert_saved(&put(&app, &l.kit, &spray, body).await);

    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let line = sold().await;
    assert_eq!((line.quantity, line.unit_price_minor), (2, SMALL));
    assert_eq!(on_hand(&l.kit, &spray).await, 6);
    ledgers_agree().await;
}

#[laravel::test]
async fn f025_as7_2_what_was_sold_before_it_had_variants_is_the_named_one(app: Application) {
    let l = Box::pin(late(&app)).await;
    let spray = old(&l, "Linen Spray", Some(8)).await;
    let sale = l.sale(2, l.from + MINUTE, &[line(&spray, 1, SMALL, &[])]);
    by_size(&app, &l.kit, &spray).await;

    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
    let line = sold().await;
    assert_eq!(line.item_name, "Linen Spray, 100 ml");
    let variant = SoldVariant::read(line.variant.as_deref()).unwrap();
    assert_eq!(variant.label(), "100 ml");
    assert_eq!(on_hand(&l.kit, &spray).await, 7);
    ledgers_agree().await;
}

#[laravel::test]
async fn f025_as7_2_an_item_with_no_named_variant_waits_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let glue = old(&l, "Glue", None).await;
    let sale = l.sale(2, l.from + MINUTE, &[line(&glue, 1, SMALL, &[])]);
    let sizes = [option("Size", &["Small", "Large"])];
    let body = variants(&sizes, &[on(&[1], 5_000), on(&[2], 9_000)], &[None]);
    assert_saved(&put(&app, &l.kit, &glue, body).await);

    let held = l.held(&app, sale, "unknown_parts").await;
    assert_eq!(held["wrong_parts"]["item"], "Glue");
    assert_eq!(held["wrong_parts"]["why"], "variants");
    assert_eq!(held["content"]["lines"][0]["name"], "Glue");
    l.accepted(&app).await;
    let line = sold().await;
    assert_eq!((line.item_name.as_str(), line.variant), ("Glue", None));
    ledgers_agree().await;
}

#[laravel::test]
async fn f025_as7_3_a_price_the_variant_never_had_waits_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let spray = old(&l, "Linen Spray", Some(8)).await;
    by_size(&app, &l.kit, &spray).await;
    let large = item(&l.kit, "Linen Spray, 200 ml").await;
    let sale = l.sale(2, now_ms(), &[line(&large, 1, SMALL, &[])]);
    let held = l.held(&app, sale, "unknown_price").await;
    assert_eq!(held["wrong_price"]["item"], "Linen Spray, 200 ml");
    assert_eq!(held["wrong_price"]["price"]["minor"], SMALL);
    assert_eq!(held["content"]["lines"][0]["name"], "Linen Spray, 200 ml");
    l.accepted(&app).await;
    assert_eq!(sold().await.unit_price_minor, SMALL);
    ledgers_agree().await;
}

#[laravel::test]
async fn f025_as7_3_a_variant_from_after_the_sale_waits_for_the_owner(app: Application) {
    let l = Box::pin(late(&app)).await;
    let spray = old(&l, "Linen Spray", Some(8)).await;
    by_size(&app, &l.kit, &spray).await;
    let large = item(&l.kit, "Linen Spray, 200 ml").await;
    let sale = l.sale(2, l.from + MINUTE, &[line(&large, 1, LARGE, &[])]);
    let held = l.held(&app, sale, "unknown_price").await;
    assert_eq!(held["wrong_price"]["item"], "Linen Spray, 200 ml");
}

#[laravel::test]
async fn f025_as7_3_an_add_on_that_was_never_for_the_variant_waits(app: Application) {
    let l = Box::pin(late(&app)).await;
    let care = f024::care(&l.kit).await;
    let shoes = f018::add(
        &l.kit,
        "Shoe Cleaning",
        app::models::ItemKind::Service,
        29_900,
    );
    let shoes = shoes.await;
    let options = [option("Type", &["Deep", "Premium"])];
    let rows = [on(&[1], 29_900), on(&[2], 49_900)];
    let mut body = variants(&options, &rows, &[Some(1)]);
    body["add_ons"] = f024::ids(&[&care.water]);
    body["variants"]["not_for"] = json!([{ "add_on": care.water.id, "option": 1, "value": 2 }]);
    assert_saved(&put(&app, &l.kit, &shoes, body).await);

    let premium = item(&l.kit, "Shoe Cleaning, Premium").await;
    let with_water = |item: &CatalogueItem, price| {
        let one = asking(line(item, 1, price, &[]), "no", "no", false);
        with_add_ons(one, &[taken(1, &care.water, 1, WATER)])
    };
    let right = l.sale(2, now_ms(), &[with_water(&shoes, 29_900)]);
    assert_eq!(outcomes(&app, &[right]).await, ["stored"]);
    let wrong = l.sale(3, now_ms(), &[with_water(&premium, 49_900)]);
    let held = l.held(&app, wrong, "unknown_parts").await;
    assert_eq!(held["wrong_parts"]["why"], "offer");
    assert_eq!(held["wrong_parts"]["taken_with"], "Shoe Cleaning, Premium");

    l.accepted(&app).await;
    let stored = Sale::query().filter(Sale::total_minor.eq(49_900 + WATER));
    assert_eq!(stored.count().await.unwrap(), 1);
    ledgers_agree().await;
}

/// Glue was in the package when it was sold, and has gone since.
#[laravel::test]
async fn f025_as7_2_a_package_with_an_item_that_went_says_which_one(app: Application) {
    let l = Box::pin(late(&app)).await;
    let glue = old(&l, "Glue", None).await;
    let wash = &l.kit.pos.wash;
    let parts = vec![part(wash, 1), part(&glue, 1)];
    let both = package(&l.kit, "Wash and Glue", 15_000, parts).await;
    let held = [holds(wash, 1), holds(&glue, 1)];
    let sale = l.sale(2, now_ms(), &[line(&both, 1, 15_000, &held)]);

    let parts = [wash, &l.kit.pos.dry]
        .map(|item| json!({ "quantity": 1, "items": [item.id], "usual": item.id }));
    assert_saved(&f024::save(&app, &l.kit, &both, json!({ "parts": parts })).await);
    let sizes = [option("Size", &["Small", "Large"])];
    let body = variants(&sizes, &[on(&[1], 5_000), on(&[2], 9_000)], &[None]);
    assert_saved(&put(&app, &l.kit, &glue, body).await);

    let held = l.held(&app, sale, "unknown_parts").await;
    assert_eq!(held["wrong_parts"]["item"], "Glue");
    assert_eq!(held["wrong_parts"]["why"], "variants");
}
