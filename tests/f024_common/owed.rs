//! An order with something added later, and one payment for both of its sales (024 US8).

use app::models::{LaterPayment, Order, Sale, Shift};
use app::services::sales_ledger;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::additions::*;
use super::f018::f014::Kit;
use super::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use super::*;

/// Two Deep Cleaning, one with Sole Unyellowing.
pub const FIRST: i64 = 2 * DEEP + SOLE;
pub const ALL: i64 = FIRST + RUSH;
pub const FLOAT: i64 = 50_000;

/// An order of [`FIRST`] and what was added to it for [`RUSH`], nothing of it paid.
pub struct Owed {
    pub kit: Kit,
    pub care: Care,
    pub token: String,
    pub order: Order,
    pub rush: Sale,
}

pub async fn owed(app: &Application) -> Owed {
    let (kit, care, token) = Box::pin(selling(app)).await;
    let order = sold_later(app, &token, &[pairs(&care)]).await;
    let rush = adds(app, &token, &order, &[taken(1, &care.rush, 1, RUSH)]).await;
    Owed {
        kit,
        care,
        token,
        order,
        rush,
    }
}

impl Owed {
    /// The record that pays `sales` in cash.
    pub fn pays(&self, sales: &[Uuid], minor: i64) -> Value {
        let sales: Vec<_> = sales.iter().map(|id| json!({ "id": id })).collect();
        json!({ "order": { "id": self.order.id }, "sales": sales, "payment": "cash",
                "amount_minor": minor })
    }

    pub fn both(&self) -> [Uuid; 2] {
        [self.order.sale_id, self.rush.id]
    }

    /// What the page sends, with `minor` shown as owed.
    pub async fn posts(&self, app: &Application, minor: i64) -> AssertablePage {
        let shift = Shift::open_in(self.kit.pos.shop.id).await.unwrap();
        let form = json!({ "submit_key": laravel::str::random(32), "payment": "cash",
            "shift_id": shift.map(|shift| shift.id), "amount_minor": minor, "release": false });
        let url = format!("/orders/{}/payments", self.order.id);
        self.owner_posts(app, &url, &form).await
    }

    pub async fn owner_posts(&self, app: &Application, url: &str, form: &Value) -> AssertablePage {
        app.post(url)
            .acting_as(&self.kit.pos.owner)
            .from(&self.kit.pos.path("/queue"))
            .json(form)
            .header("accept", "text/html")
            .follow_redirects()
            .await
            .assert_inertia()
    }

    pub async fn undoes(&self, app: &Application, payment: &LaterPayment) {
        let url = format!("/payments/{}/undo", payment.id);
        let form = json!({ "reason": "Wrong order" });
        self.owner_posts(app, &url, &form).await;
    }

    pub async fn voids(&self, app: &Application, sale: &Sale) {
        let pos = &self.kit.pos;
        request_void(app, &pos.owner, pos, sale, "Wrong item").await;
        let request = latest_request(sale).await;
        if request.decision().await.unwrap().is_none() {
            decide(app, pos, &request, "approve", "").await;
        }
    }

    /// The cash that the open shift should hold besides its float.
    pub async fn cash(&self, app: &Application) -> i64 {
        let shift = Shift::open_in(self.kit.pos.shop.id).await.unwrap().unwrap();
        let page = shift_page(app, &self.kit, shift.id).await;
        let expected = page.prop("shift.expected.minor").unwrap().as_i64().unwrap();
        expected - shift.float_minor
    }

    /// What the page of unpaid orders says is owed for it.
    pub async fn owes(&self, app: &Application) -> Option<i64> {
        let page = owner_page(app, &self.kit, "/unpaid").await;
        let orders = page.prop("orders").unwrap().as_array().unwrap();
        assert!(orders.len() <= 1);
        orders.first()?["owed"]["minor"].as_i64()
    }
}

/// The rows of the only payment, the one that the others are with first.
pub async fn rows() -> Vec<LaterPayment> {
    let mut rows = LaterPayment::query().get().await.unwrap();
    rows.sort_by_key(|row| (row.with_id.is_some(), row.amount_minor));
    rows
}

pub async fn agrees() {
    assert!(sales_ledger::check().await.unwrap().is_none());
}

pub async fn shift_page(app: &Application, kit: &Kit, shift: Uuid) -> AssertablePage {
    let page = app.get(format!("/shifts/{shift}"));
    let page = page.acting_as(&kit.pos.owner).await;
    page.assert_ok().assert_inertia()
}
