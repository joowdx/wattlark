//! 024 research R16: the update of a shop that runs on 0.1.0 changes nothing in it.

#[path = "common/shop_0_1_0.rs"]
mod shop_0_1_0;

use app::models::{Order, Sale};
use app::services::order_states;
use laravel::testing::prelude::*;
use shop_0_1_0::{history_agrees, same_rows, updated};

#[laravel::test]
async fn f024_migrates_0_1_0(_app: Application) {
    let (computer, before) = updated().await;
    same_rows(&computer.database(), &before).await;
    assert!(before["sales"].1.len() > 10 && before["later_payments"].1.len() > 3);

    let app = computer.app();
    history_agrees(&app).await;
    app.scope(async || {
        let orders = Order::query().get().await.unwrap();
        let orders = order_states::of(orders).await.unwrap();
        let numbers: Vec<i64> = orders.iter().map(|o| o.order.number).collect();
        assert!(
            [20, 21, 22, 23].iter().all(|n| numbers.contains(n)),
            "{numbers:?}"
        );
        for sale in Sale::query().get().await.unwrap() {
            let lines = sale.lines().await.unwrap();
            let total: i64 = lines.iter().map(|l| l.line_total_minor).sum();
            assert_eq!(sale.total_minor, total);
        }
    })
    .await;
}

#[laravel::test]
async fn f024_the_updated_shop_starts_and_serves(_app: Application) {
    let (computer, _) = updated().await;
    let running = computer.start(0).await;
    let answer = running.app.get("/up").await;
    running.stop().await;
    answer.assert_ok();
}
