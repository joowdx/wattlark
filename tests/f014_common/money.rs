//! Sales to be paid later and the money taken for them: the owner's through the web, an attendant's
//! through the actions that the app's records run.

use app::actions::later_payments::{self, NewLaterPayment};
use app::actions::places::Place;
use app::actions::sale_payments::{NewPayment, NewReference};
use app::actions::{Made, RecordId, payment_undos, sales, shifts};
use app::models::{
    LaterPayment, LaterPaymentPolicy, Order, Outcome, PaymentUndoRequest, Phone, RefSource, Shift,
    User,
};
use app::support::Money;
use laravel::auth::Authorizable;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::f003::phone;
use super::{Floor, SEC};

/// By GCash's `version` with a reference that was typed.
pub fn by_reference(version: Uuid, number: &str) -> NewPayment {
    NewPayment::Method {
        version,
        reference: Some(NewReference {
            number: number.to_owned(),
            source: RefSource::Typed,
            read: None,
        }),
        photo: None,
    }
}

fn new(payment: NewPayment) -> NewLaterPayment {
    NewLaterPayment {
        submit_key: laravel::str::random(32),
        payment,
        sales: None,
        shown_minor: None,
        release: false,
        things: None,
    }
}

/// What a page posts for cash, with `changes` in place of it.
pub fn payment_form(shift: Option<&Shift>, changes: Value) -> Value {
    let mut form = json!({
        "submit_key": laravel::str::random(32),
        "shift_id": shift.map(|s| s.id),
        "payment": "cash",
        "release": false,
    });
    for (key, value) in changes.as_object().unwrap() {
        form[key] = value.clone();
    }
    form
}

impl Floor<'_> {
    pub async fn opens(&self, user: &User) -> Shift {
        let shift = phone::open(user, &self.p, 50_000).await.unwrap();
        self.wait(SEC);
        shift
    }

    /// Opens a shift of `user` whether or not another is open, as a tablet with no connection does.
    pub async fn opens_offline(&self, user: &User) -> Shift {
        let phone = self.tablet().await;
        let made = self.waited(phone, laravel::str::random(32), self.now());
        let float = Money(50_000);
        let shift = shifts::open(user, self.p.shop.id, float, Some(phone), &made).await;
        self.wait(SEC);
        shift.unwrap()
    }

    async fn tablet(&self) -> Uuid {
        let phone = Phone::factory().recycle(&self.p.shop).create().await;
        phone.unwrap().id
    }

    /// Made at `ms` on a tablet that had no connection until now.
    fn waited(&self, phone_id: Uuid, key: String, ms: i64) -> Made {
        Made {
            ms,
            arrived_ms: self.now(),
            certain: true,
            record: Some(RecordId {
                phone_id,
                key,
                seq: 1,
                waited: true,
                accepted: None,
            }),
        }
    }

    /// Closes with `counted` in the drawer.
    pub async fn closes(&self, user: &User, shift: &Shift, counted: i64) -> Shift {
        let shift = phone::close(user, shift, counted).await.unwrap();
        self.wait(SEC);
        shift
    }

    /// `washes` and `dries` to be paid later, sold by the owner in `shift` or with none open.
    pub async fn sell_later(&self, shift: Option<&Shift>, washes: i64, dries: i64) -> Order {
        let place = Place::Shown {
            shop: self.p.shop.id,
            shift: shift.map(|s| s.id),
        };
        self.later(&self.p.owner, place, washes, dries).await
    }

    /// The same, sold by `user` in their own `shift`.
    pub async fn sold_later_by(&self, user: &User, shift: &Shift, washes: i64) -> Order {
        self.later(user, Place::Shift(shift), washes, 0).await
    }

    async fn later(&self, user: &User, place: Place<'_>, washes: i64, dries: i64) -> Order {
        let mut new = self.new_sale(washes, dries, Some("Mrs. Reyes"));
        new.payment = NewPayment::Later;
        let made = Made::at(self.now());
        let sale = sales::record(user, place, new, None, &made).await.unwrap();
        self.wait(SEC);
        Order::of_sale(sale.id).await.unwrap().unwrap()
    }

    /// `user` takes the money in their `shift`, waiting for the server's answer.
    pub async fn takes(
        &self,
        user: &User,
        shift: &Shift,
        order: &Order,
        payment: NewPayment,
    ) -> laravel::Result<LaterPayment> {
        let place = Place::Shift(shift);
        let made = Made::at(self.now());
        let taken = later_payments::take(user, order, place, new(payment), None, &made).await;
        self.wait(SEC);
        taken
    }

    pub async fn takes_cash(&self, user: &User, shift: &Shift, order: &Order) -> LaterPayment {
        let taken = self.takes(user, shift, order, NewPayment::Cash).await;
        taken.unwrap()
    }

    /// `user` took cash at `made_ms` on a tablet that had no connection until now.
    pub async fn took_offline(
        &self,
        user: &User,
        shift: &Shift,
        order: &Order,
        made_ms: i64,
    ) -> LaterPayment {
        let phone = self.tablet().await;
        let new = new(NewPayment::Cash);
        let made = self.waited(phone, new.submit_key.clone(), made_ms);
        let place = Place::Shift(shift);
        let taken = later_payments::take(user, order, place, new, Some(phone), &made).await;
        self.wait(SEC);
        taken.unwrap()
    }

    /// The owner takes the money on the web, with `shift` shown; `changes` replace what a page
    /// posts for cash.
    pub async fn pays(
        &self,
        order: &Order,
        shift: Option<&Shift>,
        changes: Value,
    ) -> AssertablePage {
        let url = format!("/orders/{}/payments", order.id);
        let mut form = payment_form(shift, changes);
        if form["amount_minor"].is_null() {
            form["amount_minor"] = json!(self.sale(order).await.total_minor);
        }
        let page = self.owner_posts(&url, &form).await;
        self.wait(SEC);
        page
    }

    /// Posts as the owner from the queue page; returns the page it lands on.
    pub async fn owner_posts(&self, url: &str, body: &Value) -> AssertablePage {
        self.app
            .post(url)
            .acting_as(&self.p.owner)
            .from(&self.p.path("/queue"))
            .json(body)
            .follow_redirects()
            .await
            .assert_inertia()
    }

    /// Posts as the owner what no page sends; returns the errors of its fields.
    pub async fn refused_input(&self, url: &str, body: &Value) -> Value {
        let post = self.app.post(url).acting_as(&self.p.owner).json(body).await;
        post.assert_status(422);
        serde_json::from_str::<Value>(&post.text()).unwrap()["errors"].take()
    }

    pub async fn owner_opens(&self, url: &str) -> AssertablePage {
        self.app
            .get(url)
            .acting_as(&self.p.owner)
            .await
            .assert_inertia()
    }

    pub async fn shift_page(&self, shift: &Shift) -> AssertablePage {
        self.owner_opens(&format!("/shifts/{}", shift.id)).await
    }

    pub async fn unpaid(&self) -> AssertablePage {
        self.owner_opens(&self.p.path("/unpaid")).await
    }

    /// `user` asks from the app that `payment` be taken back.
    pub async fn asks_undo(
        &self,
        user: &User,
        payment: &LaterPayment,
    ) -> laravel::Result<PaymentUndoRequest> {
        user.authorize(LaterPaymentPolicy::request_undo, payment)
            .await?;
        let made = Made::at(self.now());
        let asked = payment_undos::request(user, payment, "Wrong order", None, &made).await;
        self.wait(SEC);
        asked
    }

    pub async fn answers(&self, request: &PaymentUndoRequest, outcome: Outcome) -> AssertablePage {
        let url = format!("/undos/{}/decision", request.id);
        let page = self.owner_posts(&url, &json!({ "outcome": outcome })).await;
        self.wait(SEC);
        page
    }

    /// The owner takes `payment` back.
    pub async fn undoes(&self, payment: &LaterPayment) -> AssertablePage {
        let url = format!("/payments/{}/undo", payment.id);
        let page = self
            .owner_posts(&url, &json!({ "reason": "Wrong order" }))
            .await;
        self.wait(SEC);
        page
    }
}

/// The numbers of the orders a page lists under `prop`.
pub fn numbers(page: &AssertablePage, prop: &str) -> Vec<i64> {
    let rows = page.prop(prop).unwrap().as_array().unwrap().iter();
    rows.map(|row| match row.get("order") {
        Some(order) => order["number"].as_i64().unwrap(),
        None => row["number"].as_i64().unwrap(),
    })
    .collect()
}
