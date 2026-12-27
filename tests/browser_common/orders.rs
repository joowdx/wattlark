//! Orders of the queue, for the pages that show one.

use app::models::{
    CatalogueItem, ItemKind, LineSpec, Machine, Order, Payment, Phone, QueueStep, Sale, SaleName,
    Shop, User,
};
use laravel::model::create;
use laravel::str::Uuid;

// Some browser programs have it from `f003_common` or `f014_common` too.
#[allow(clippy::duplicate_mod)]
#[path = "../f003_common/queue.rs"]
pub mod queue;

use queue::{Step, order_of};

const MIN: i64 = 60_000;

/// An order of `shop` released today before it was ready, with a step of every outcome, from a
/// tablet and from the web. Another one is still in `machine`, and neither is paid.
pub async fn an_order_with_steps(shop: Uuid, machine: Uuid) -> Uuid {
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let machine = Machine::find(machine).await.unwrap().expect("the machine");
    let by = User::factory().attendant(shop.id).create().await.unwrap();
    let phone = Phone::factory().recycle(&shop).create().await.unwrap();
    let now = app::support::now_ms();
    let put_in = |no| Step {
        run: Some((machine.kind, no)),
        machine: Some(machine.id),
        ..Step::new(QueueStep::PutIn)
    };

    let (sale, order) = sold(&shop, &by, now - 5 * MIN).await;
    create!(SaleName {
        shop_id: shop.id,
        sale_id: sale.id,
        name: "A name of forty letters, the longest one".to_owned(),
        ts_ms: sale.ts_ms,
    })
    .await
    .unwrap();
    let late = Step {
        from: Some((phone.id, 2 * MIN)),
        ..put_in(1)
    };
    late.save(&sale, &order, now - 4 * MIN).await;
    put_in(1).save(&sale, &order, now - 3 * MIN).await;
    let taken_out = Step {
        machine: None,
        step: QueueStep::TakeOut,
        ..put_in(1)
    };
    let undone = taken_out.save(&sale, &order, now - 2 * MIN).await;
    let undo = Step {
        undoes: Some(undone.id),
        ..Step::new(QueueStep::Undo)
    };
    undo.save(&sale, &order, now - 2 * MIN + 1).await;
    let release = Step {
        reason: Some("The customer dries it at home, it goes back wet"),
        ..Step::new(QueueStep::Released)
    };
    release.save(&sale, &order, now - MIN).await;

    let (sale, still_in) = sold(&shop, &by, now - MIN).await;
    put_in(1).save(&sale, &still_in, now - MIN).await;
    order.id
}

/// A sale of one wash to be paid later, with its order.
async fn sold(shop: &Shop, by: &User, ts_ms: i64) -> (Sale, Order) {
    let wash = CatalogueItem::factory()
        .recycle(shop)
        .of(ItemKind::Washer)
        .create()
        .await
        .unwrap();
    let sale = a_sale_of(shop, by, &wash, ts_ms).await;
    let order = order_of(&sale).await;
    (sale, order)
}

/// A sale of one `item` from the web, to be paid later.
pub async fn a_sale_of(shop: &Shop, by: &User, item: &CatalogueItem, ts_ms: i64) -> Sale {
    let line = LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: item.kind,
        quantity: 1,
        unit_price_minor: 6_000,
    };
    Sale::factory()
        .recycle(shop)
        .recycle(by)
        .no_shift()
        .state(move |sale, _| sale.payment(Payment::Later).ts_ms(ts_ms).arrived_ms(ts_ms))
        .lines(vec![line])
        .create()
        .await
        .unwrap()
}
