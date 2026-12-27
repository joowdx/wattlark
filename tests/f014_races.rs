//! 014: two of the shop's people at the same moment. The save that comes second is answered, not
//! failed, and the queue counts one.

use crate::f014_common;

use app::actions::Made;
use app::actions::later_payments::{self, NewLaterPayment};
use app::actions::places::Place;
use app::actions::queue_steps::{self, Into as Load, NewStep, NewSteps};
use app::actions::sale_payments::NewPayment;
use app::actions::sales;
use app::models::{Machine, MachineKind, Order};
use app::services::order_replay::Stage;
use f014_common::*;
use laravel::testing::prelude::*;
use tempfile::TempDir;

const ROUNDS: usize = 20;

thread_local! {
    /// Deleted when the test's thread ends.
    static DIR: TempDir = TempDir::new().unwrap();
}

/// An app on its own database file. The usual test app keeps the whole test in one transaction
/// on one connection, where writers never meet.
fn on_its_own_file() -> Application {
    let file = DIR.with(|dir| dir.path().join("shop.db"));
    let url = format!(
        "sqlite://{}?mode=rwc&journal_mode=wal&synchronous=normal",
        file.display()
    );
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", url)
        .create()
}

async fn migrated_floor(app: &Application) -> Floor<'_> {
    app.command("migrate --force").await.assert_successful();
    floor(app).await
}

/// Puts the first wash of `order` in `machine`, as a page that showed no step yet; the refusal's
/// message when it is refused.
async fn load(f: &Floor<'_>, order: &Order, machine: &Machine) -> Result<(), String> {
    let new = NewSteps {
        submit_key: laravel::str::random(32),
        after: None,
        steps: vec![NewStep::PutIn(Load {
            run: run(MachineKind::Washer, 1),
            machine: machine.id,
            others: None,
            running: None,
        })],
    };
    queue_steps::mark(&f.p.owner, order, new, None, &Made::at(f.now()))
        .await
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[laravel::test(app = on_its_own_file)]
async fn f014_fr016_one_wash_put_in_by_two_people_counts_once(app: Application) {
    let f = migrated_floor(&app).await;
    for round in 0..ROUNDS {
        let order = f.sell(1, 0, None).await;
        let (one, two) = tokio::join!(load(&f, &order, &f.p.washer), load(&f, &order, &f.washer2));
        assert!(one.is_ok() != two.is_ok(), "round {round}: {one:?} {two:?}");
        let refusal = one.and(two).unwrap_err();
        assert!(refusal.contains("just changed"), "{refusal}");
        assert_eq!(entries(&order).await.len(), 1);
        f.wait(SEC);
        f.marked(&order, &[step("packed")]).await;
        f.marked(&order, &[step("released")]).await;
    }
    assert_history_agrees().await;
}

#[laravel::test(app = on_its_own_file)]
async fn f014_fr016_two_orders_for_one_machine_the_second_is_asked(app: Application) {
    let f = migrated_floor(&app).await;
    for round in 0..ROUNDS {
        let (ana, ben) = (f.sell(1, 0, None).await, f.sell(1, 0, None).await);
        let (one, two) = tokio::join!(load(&f, &ana, &f.washer2), load(&f, &ben, &f.washer2));
        assert!(one.is_ok() != two.is_ok(), "round {round}: {one:?} {two:?}");
        let refusal = one.and(two).unwrap_err();
        assert!(refusal.contains("is in Washer 2"), "{refusal}");
        f.wait(SEC);
        for order in [&ana, &ben] {
            if f.stage(order).await == Stage::Washing {
                f.marked(order, &[on("take_out", wash(1))]).await;
            }
        }
    }
}

#[laravel::test(app = on_its_own_file)]
async fn f014_fr003_sales_at_once_get_numbers_of_their_own(app: Application) {
    let f = migrated_floor(&app).await;
    let sell = async || {
        let place = Place::Shown {
            shop: f.p.shop.id,
            shift: None,
        };
        let made = Made::at(f.now());
        sales::record(&f.p.owner, place, f.new_sale(1, 0, None), None, &made).await
    };
    for _ in 0..ROUNDS {
        let (one, two, three) = tokio::join!(sell(), sell(), sell());
        one.unwrap();
        two.unwrap();
        three.unwrap();
    }
    let orders = Order::query().get().await.unwrap();
    let mut numbers: Vec<_> = orders.iter().map(|o| o.number).collect();
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(numbers.len(), 3 * ROUNDS);
    assert_history_agrees().await;
}

#[laravel::test(app = on_its_own_file)]
async fn f014_fr032_two_payments_at_once_pay_once(app: Application) {
    let f = migrated_floor(&app).await;
    for round in 0..ROUNDS {
        let order = f.sell_later(None, 1, 0).await;
        let pay = async || {
            let new = NewLaterPayment {
                submit_key: laravel::str::random(32),
                payment: NewPayment::Cash,
                sales: None,
                shown_minor: None,
                release: false,
                things: None,
            };
            let place = Place::Shown {
                shop: f.p.shop.id,
                shift: None,
            };
            let made = Made::at(f.now());
            later_payments::take(&f.p.owner, &order, place, new, None, &made).await
        };
        let (one, two) = tokio::join!(pay(), pay());
        assert!(one.is_ok() != two.is_ok(), "round {round}: {one:?} {two:?}");
        assert_eq!(f003::phone::status(one.and(two)), 409);
        f.wait(SEC);
    }
    assert_eq!(f003::count("later_payments").await, ROUNDS as i64);
    assert_history_agrees().await;
}
