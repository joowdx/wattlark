//! 016 SC-004 over generated days: the same day of sales, voids, stock entries and price changes
//! ends the same whether or not pictures are changed in the middle of it.

mod f011_common;

use std::sync::Arc;

use app::actions::reconciliations::{Period, reconcile};
use app::models::{
    AuditAction, AuditEntity, CatalogueItem, ChainStatus, ItemPrice, ReconciliationInputs, Shift,
    item_picture,
};
use app::services::{AuditGate, Clock, sales_ledger};
use app::support::fake::ManualClock;
use f011_common::f010::f003::shifts::{at, set};
use f011_common::f010::f003::voids::request_void;
use f011_common::f010::f003::*;
use f011_common::owner_sells;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const MIN: i64 = 60_000;

/// A shop with machine loads, sachets and shoe cleaning to sell.
struct Kit {
    pos: Pos,
    product: CatalogueItem,
    service: CatalogueItem,
}

async fn kit() -> Kit {
    let pos = pos().await;
    let product = CatalogueItem::factory()
        .recycle(&pos.shop)
        .product("sachet")
        .state(|i, _| i.name("Detergent sachet"))
        .priced(1_500, pos.owner.id)
        .create()
        .await
        .unwrap();
    let service = CatalogueItem::factory()
        .recycle(&pos.shop)
        .service()
        .state(|i, _| i.name("Shoe cleaning"))
        .priced(25_000, pos.owner.id)
        .create()
        .await
        .unwrap();
    // The ledger check wants an entry for each price and payment method, as the
    // owner's forms write.
    let prices = ItemPrice::query().filter(ItemPrice::shop_id.eq(pos.shop.id));
    for price in prices.get().await.unwrap() {
        let (data, act) = (sales_ledger::price_data(&price), AuditAction::Create);
        let item = price.item_id;
        ledger::record(&pos.owner, &pos.shop, AuditEntity::Item, item, act, data).await;
    }
    let (data, act) = (
        sales_ledger::method_data(&pos.gcash, None),
        AuditAction::Create,
    );
    let (entity, method) = (AuditEntity::PaymentMethod, pos.gcash.method_id);
    ledger::record(&pos.owner, &pos.shop, entity, method, act, data).await;
    Kit {
        pos,
        product,
        service,
    }
}

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % sides) as usize
    }
}

/// `value` with no picture and, when `alike`, nothing that differs between two shops: ids, and
/// the times and names made from them.
fn plain(value: &Value, alike: bool) -> Value {
    match value {
        Value::Array(list) => list.iter().map(|v| plain(v, alike)).collect(),
        Value::Object(map) => map
            .iter()
            .filter(|(k, _)| !["icon", "colour"].contains(&k.as_str()))
            .filter(|(k, _)| !alike || !(*k == "id" || k.ends_with("_id") || k.ends_with("_ms")))
            .map(|(k, v)| (k.clone(), plain(v, alike)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

/// Every sale, total, stock count and machine check the owner can read of the day.
async fn figures(app: &Application, k: &Kit, shift: &Shift, now: i64) -> Value {
    let p = &k.pos;
    let mut all = serde_json::Map::new();
    for (path, props) in [
        (
            format!("/shifts/{}", shift.id),
            ["shift", "sales"].as_slice(),
        ),
        (p.path("/item-sales"), &["rows", "total"]),
        (p.path("/stock"), &["rows"]),
        (
            format!("/items/{}/stock", k.product.id),
            &["entries", "report"],
        ),
    ] {
        let page = app
            .get(&path)
            .acting_as(&p.owner)
            .await
            .assert_ok()
            .assert_inertia();
        for (n, prop) in props.iter().enumerate() {
            let key = format!("{} {n} {prop}", path.rsplit('/').next().unwrap().len());
            all.insert(key, page.prop(prop).unwrap().clone());
        }
    }
    let period = Period::Shift(shift.id);
    let inputs = ReconciliationInputs::load(p.shop.id, &period, 15 * MIN, now)
        .await
        .unwrap();
    let checked = reconcile(&inputs, &period, 15 * MIN, now);
    let rows = checked.rows.iter().map(|r| {
        json!([
            r.machine.name,
            r.sold,
            r.voided,
            r.counted,
            format!("{:?}", r.verdict)
        ])
    });
    all.insert("machine check".to_owned(), rows.collect());
    all.into()
}

async fn stock_in(app: &Application, k: &Kit, quantity: usize) {
    let before = count("stock_entries").await;
    app.post(k.pos.path("/stock-entries"))
        .acting_as(&k.pos.owner)
        .form([
            ("submit_key", laravel::str::random(20)),
            ("type", "stock_in".to_owned()),
            ("entries[0][item_id]", k.product.id.to_string()),
            ("entries[0][quantity]", quantity.to_string()),
        ])
        .await
        .assert_redirect();
    assert_eq!(count("stock_entries").await, before + 1);
}

async fn change(app: &Application, k: &Kit, item: &CatalogueItem, form: Vec<(&str, String)>) {
    let answer = app
        .patch(format!("/items/{}", item.id))
        .acting_as(&k.pos.owner)
        .form(form)
        .await;
    answer.assert_redirect();
}

/// The day that `seed` deals, from 09:00 on `date`; the pictures change only when `pictures`.
/// Returns its figures, and how many pictures changed.
async fn day(app: &Application, date: &str, seed: u64, pictures: bool) -> (Value, usize) {
    let k = kit().await;
    let p = &k.pos;
    let clock = ManualClock::new(at(p, &format!("{date}T06:00")));
    app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
    set(p, &clock, &format!("{date}T09:00"));
    let shift = open_shift(app, &p.ana, p).await;
    stock_in(app, &k, 24).await;
    let mut dice = Dice(seed);
    let mut sales = Vec::new();
    let mut changed = 0;
    for n in 0..40 {
        clock.advance(MIN);
        let (step, one, two) = (dice.roll(8), dice.roll(13), dice.roll(13));
        match step {
            0..=2 => {
                let item = [&p.wash, &p.dry, &k.product, &k.service][one % 4];
                let lines = [p.line(item, 1 + two as i64 % 3).await];
                let reference = format!("GC2026{seed}{n}");
                let gcash = (two % 2 == 0).then_some(reference.as_str());
                sales.push(owner_sells(app, p, Some(&shift), gcash, &lines).await);
            }
            3 if !sales.is_empty() => {
                let sale = sales.remove(one % sales.len());
                request_void(app, &p.owner, p, &sale, "wrong item")
                    .await
                    .assert_redirect_to(p.counter());
            }
            4 => {
                stock_in(app, &k, one + 1).await;
            }
            5 => {
                let item = [&k.product, &k.service][one % 2];
                change(app, &k, item, vec![("price", format!("{}.00", 10 + two))]).await;
            }
            _ if pictures => {
                let item = [&k.product, &k.service][n % 2];
                let icon = item_picture::icons(item.kind)[one].0;
                let before = figures(app, &k, &shift, clock.wall_ms()).await;
                let entries = count("audit_log").await;
                let form = vec![("icon", icon.to_owned()), ("colour", two.to_string())];
                change(app, &k, item, form).await;
                let stored = CatalogueItem::find_or_fail(item.id).await.unwrap();
                assert_eq!(
                    (stored.icon.as_deref(), stored.colour),
                    (Some(icon), Some(two as i64))
                );
                changed += usize::from(count("audit_log").await > entries);
                let after = figures(app, &k, &shift, clock.wall_ms()).await;
                assert_eq!(plain(&after, false), plain(&before, false), "step {n}");
            }
            _ => {}
        }
    }
    assert!(!sales.is_empty(), "nothing was sold");
    let figures = figures(app, &k, &shift, clock.wall_ms()).await;
    (plain(&figures, true), changed)
}

#[laravel::test]
async fn f016_sc004_changing_pictures_changes_no_figure(app: Application) {
    for (n, seed) in [0x5eed_2026_1224, 7, 99].into_iter().enumerate() {
        let (first, second) = (format!("2026-11-{n}1"), format!("2026-11-{n}5"));
        let (without, none) = day(&app, &first, seed, false).await;
        make_way().await;
        let (with, changed) = day(&app, &second, seed, true).await;
        make_way().await;
        assert_eq!(none, 0);
        assert!(changed > 3, "seed {seed}: only {changed} pictures changed");
        assert_eq!(with, without, "seed {seed}");
    }
    // The chain, and every sale, price and stock row against it.
    let status = AuditGate::new(true).verify().await.unwrap();
    assert!(matches!(status, ChainStatus::Intact { .. }), "{status:?}");
}

/// The next day's people have the same names.
async fn make_way() {
    let sql = "UPDATE users SET username = username || '-' || substr(id, -6)
               WHERE username NOT LIKE '%-%'";
    ledger::run(sql).await.unwrap();
}
