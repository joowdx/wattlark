//! What the owner does on the Payment methods page, for the tests of spec 015.

#![allow(dead_code)]

use app::models::{PaymentCode, PaymentMethodVersion, Sale};
use laravel::http::client::Attachment;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::f003_common::*;

pub type Form<'a> = [(&'a str, &'a str)];

/// The page after `request`, sent from the list.
async fn sent(p: &Pos, request: TestRequest) -> AssertablePage {
    request
        .acting_as(&p.owner)
        .from(&p.path("/payment-methods"))
        .follow_redirects()
        .await
        .assert_inertia()
}

pub async fn list(app: &Application, p: &Pos) -> Vec<Value> {
    let page = app.get(p.path("/payment-methods")).acting_as(&p.owner);
    let page = page.await.assert_inertia();
    page.prop("methods").unwrap().as_array().unwrap().clone()
}

/// The row of the method called `name` in the owner's list.
pub async fn row(app: &Application, p: &Pos, name: &str) -> Value {
    let mut rows = list(app, p).await.into_iter();
    rows.find(|m| m["name"] == name)
        .unwrap_or_else(|| panic!("{name} is not in the list"))
}

pub async fn add(app: &Application, p: &Pos, form: &Form<'_>) -> AssertablePage {
    let request = app.post(p.path("/payment-methods")).form(form.to_vec());
    sent(p, request).await
}

/// Adds a method called `name` with a number.
pub async fn add_named(app: &Application, p: &Pos, name: &str) -> AssertablePage {
    let form = [
        ("name", name),
        ("number", "0917 555 0199"),
        ("asks_reference", "1"),
    ];
    add(app, p, &form).await
}

/// Adds a method with the code `content` and gives it as it is stored.
pub async fn add_code(
    app: &Application,
    p: &Pos,
    name: &str,
    content: &str,
) -> PaymentMethodVersion {
    let form = [
        ("name", name),
        ("asks_reference", "1"),
        ("content", content),
    ];
    add(app, p, &form).await.missing("errors._code");
    current(p, name).await
}

pub async fn change(
    app: &Application,
    p: &Pos,
    method: &PaymentMethodVersion,
    form: &Form<'_>,
) -> AssertablePage {
    let url = format!("/payment-methods/{}", method.method_id);
    sent(p, app.patch(url).form(form.to_vec())).await
}

pub async fn delete(app: &Application, p: &Pos, method: &PaymentMethodVersion) -> AssertablePage {
    let url = format!("/payment-methods/{}", method.method_id);
    sent(p, app.delete(url)).await
}

/// Gives the page a `picture`, for `method` when it is to get the code.
pub async fn read(
    app: &Application,
    p: &Pos,
    picture: Vec<u8>,
    method: Option<&PaymentMethodVersion>,
) -> AssertablePage {
    let mut form = vec![];
    if let Some(method) = method {
        form.push(("method_id", method.method_id.to_string()));
    }
    let picture = Attachment::from_data(picture, "code.png");
    let request = app
        .post(p.path("/payment-code-readings"))
        .form(form)
        .attach("picture", picture);
    sent(p, request).await
}

pub async fn give_code(
    app: &Application,
    p: &Pos,
    method: &PaymentMethodVersion,
    form: &Form<'_>,
) -> AssertablePage {
    let url = format!("/payment-methods/{}/code", method.method_id);
    sent(p, app.put(url).form(form.to_vec())).await
}

/// Answers the try-out of the code that `method` had.
pub async fn answer(
    app: &Application,
    p: &Pos,
    method: &PaymentMethodVersion,
    worked: bool,
) -> AssertablePage {
    let url = format!("/payment-methods/{}/code-trial", method.method_id);
    let form = [
        ("code_id", method.code_id.unwrap().to_string()),
        ("worked", if worked { "1" } else { "0" }.to_owned()),
    ];
    sent(p, app.post(url).form(form)).await
}

/// The method called `name` as it is now.
pub async fn current(p: &Pos, name: &str) -> PaymentMethodVersion {
    PaymentMethodVersion::query()
        .filter(PaymentMethodVersion::shop_id.eq(p.shop.id))
        .filter(PaymentMethodVersion::superseded_ms.is_null())
        .filter(PaymentMethodVersion::name.eq(name))
        .first()
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("no method is called {name} now"))
}

pub async fn code_of(version: &PaymentMethodVersion) -> PaymentCode {
    let code = PaymentCode::of(version).await.unwrap();
    code.unwrap_or_else(|| panic!("{} has no code", version.name))
}

/// The names the counter offers besides cash.
pub async fn offered(app: &Application, p: &Pos) -> Vec<String> {
    let page = app.get(p.counter()).acting_as(&p.owner).await;
    let page = page.assert_inertia();
    let methods = page.prop("methods").unwrap().as_array().unwrap();
    let names = methods.iter().map(|m| m["name"].as_str().unwrap());
    names.map(str::to_owned).collect()
}

pub async fn sell_by(app: &Application, p: &Pos, version: Uuid, reference: Option<&str>) -> Sale {
    let line = p.line(&p.detergent, 1).await;
    let key = submit_key(app, &p.owner, p).await;
    let mut form = paid_form(&key, Some(version), reference, &[line]);
    form.push(("shift_id".to_owned(), String::new()));
    app.post(p.path("/sales"))
        .acting_as(&p.owner)
        .from(&p.counter())
        .form(form)
        .follow_redirects()
        .await
        .assert_inertia()
        .missing("errors._code");
    let sale = last_sale().await;
    assert_eq!(sale.payment_version_id, Some(version));
    sale
}
