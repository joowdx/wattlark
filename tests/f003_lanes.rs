//! 003 AS5-2 to AS5-5: an attendant works in their own shop's open shift only, is signed out by
//! the close or after 15 idle minutes, and may use two devices on the same shift.

mod f003_common;

use app::models::Shift;
use f003_common::voids::*;
use f003_common::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn sign_in(app: &Application, username: &str) -> TestResponse {
    let r = app
        .post("/login")
        .from("/login")
        .form([("username", username), ("password", "password")])
        .await;
    r.assert_authenticated();
    r
}

async fn still_open(shift: &Shift) -> bool {
    Shift::find(shift.id).await.unwrap().unwrap().is_open()
}

#[laravel::test]
async fn f003_as5_2_another_attendants_shift_or_sale_is_not_found(app: Application) {
    let p = pos().await;
    let bens = open_shift(&app, &p.ben, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ben, &p, &bens, None, &lines).await;

    record(&app, &p.ana, &p, &bens, sale_form("k1", None, &lines))
        .await
        .assert_status(404);
    app.post(format!("/shifts/{}/closing", bens.id))
        .acting_as(&p.ana)
        .form([("counted", "0")])
        .await
        .assert_status(404);
    request_void(&app, &p.ana, &p, &sale, "wrong item")
        .await
        .assert_status(404);
    assert!(still_open(&bens).await);
    assert_eq!((count("sales").await, count("void_requests").await), (1, 0));
}

#[laravel::test]
async fn f003_as5_3_closing_signs_the_attendant_out(app: Application) {
    let p = pos().await;
    let login = sign_in(&app, "ana").await;
    app.post(p.path("/shifts"))
        .with_cookies_from(&login)
        .from(&p.counter())
        .form([("float", "500.00")])
        .await
        .assert_redirect_to(p.counter());
    let shift = Shift::query().first().await.unwrap().unwrap();

    let closed = app
        .post(format!("/shifts/{}/closing", shift.id))
        .with_cookies_from(&login)
        .from(&p.counter())
        .form([("counted", "500.00")])
        .await;
    closed.assert_redirect_to("/login").assert_guest();
    app.get(p.counter())
        .with_cookies_from(&closed)
        .await
        .assert_redirect_to("/login");
    assert!(!still_open(&shift).await);
}

#[laravel::test]
async fn f003_as5_4_an_idle_attendant_signs_in_again(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let ana = sign_in(&app, "ana").await;
    let owner = sign_in(&app, "owner").await;
    let ana = app.get(p.counter()).with_cookies_from(&ana).await;
    ana.assert_ok();

    // Fourteen quiet minutes are fine; fifteen sign her out, and the shift waits for her.
    app.travel(14.minutes());
    let ana = app.get(p.counter()).with_cookies_from(&ana).await;
    ana.assert_ok();
    app.travel(15.minutes());
    app.get(p.counter())
        .with_cookies_from(&ana)
        .await
        .assert_redirect_to("/login");
    assert!(still_open(&shift).await);
    let back = sign_in(&app, "ana").await;
    app.get(p.counter())
        .with_cookies_from(&back)
        .await
        .assert_inertia()
        .equals("state", "own_open");

    // The owner idle for as long stays signed in.
    app.get(p.path("/status"))
        .with_cookies_from(&owner)
        .await
        .assert_ok();
}

#[laravel::test]
async fn f003_as5_5_another_shop_is_not_found(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let lines = [p.line(&p.wash, 1).await];
    let sale = sell(&app, &p.ana, &p, &shift, None, &lines).await;

    app.get(p.counter())
        .acting_as(&p.stranger)
        .await
        .assert_status(404);
    app.post(p.path("/shifts"))
        .acting_as(&p.stranger)
        .form([("float", "0")])
        .await
        .assert_status(404);
    record(&app, &p.stranger, &p, &shift, sale_form("k1", None, &lines))
        .await
        .assert_status(404);
    app.post(format!("/shifts/{}/closing", shift.id))
        .acting_as(&p.stranger)
        .form([("counted", "0")])
        .await
        .assert_status(404);
    request_void(&app, &p.stranger, &p, &sale, "wrong item")
        .await
        .assert_status(404);
    assert!(still_open(&shift).await);
    assert_eq!(count("sales").await, 1);
}

#[laravel::test]
async fn f003_as5_2_two_devices_share_the_open_shift(app: Application) {
    let p = pos().await;
    let phone = sign_in(&app, "ana").await;
    let till = sign_in(&app, "ana").await;
    app.post(p.path("/shifts"))
        .with_cookies_from(&phone)
        .from(&p.counter())
        .form([("float", "500.00")])
        .await
        .assert_redirect_to(p.counter());
    let shift = Shift::query().first().await.unwrap().unwrap();

    let page = app.get(p.counter()).with_cookies_from(&till).await;
    let page = page.assert_inertia();
    page.equals("state", "own_open")
        .equals("open_shift.id", serde_json::json!(shift.id));
    let key = page
        .prop("submit_key")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    app.post(format!("/shifts/{}/sales", shift.id))
        .with_cookies_from(&till)
        .from(&p.counter())
        .form(sale_form(&key, None, &[p.line(&p.wash, 1).await]))
        .await
        .assert_redirect_to(p.counter());
    app.get(p.counter())
        .with_cookies_from(&phone)
        .await
        .assert_inertia()
        .has_count("sales", 1);
}
