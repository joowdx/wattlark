//! 017: what the web and the app read about a running machine (contracts/owner-web.md,
//! contracts/attendant-api.md `GET /queue`).

use crate::f017_common;

use f017_common::*;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn f017_as1_4_the_orders_page_shows_what_was_said(app: Application) {
    let f = floor(&app).await;
    f.running(&f.washer2).await;
    let order = f.sell(2, 0, None).await;
    f.marked(&order, &[put_in(wash(1), &f.p.washer)]).await;
    f.wait(MIN);
    let step = said(put_in(wash(2), &f.washer2), "stopped");
    f.marked(&order, &[step]).await;
    let path = format!("/orders/{}", order.id);
    let page = app.get(path).acting_as(&f.p.owner).await.assert_inertia();
    page.equals("steps.0.running", Value::Null)
        .equals("steps.1.running", "stopped")
        .equals("order.runs.0.old_run_until_ms", Value::Null)
        .equals("order.runs.1.old_run_until_ms", f.now() - SEC + 10 * MIN);
}
