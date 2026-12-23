//! 003 AS5-2 to AS5-5: an attendant works in their own shop's open shift only, from the shop's
//! phone since 010 FR-023; no attendant session is left on a shared browser, an idle one ends,
//! and the owner may use two browsers on the same shift.

mod f010_common;

use app::models::Shift;
use f010_common::f003::*;
use f010_common::{api_get, kit, sign_in};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn web_sign_in(app: &Application, username: &str) -> TestResponse {
    app.post("/login")
        .from("/login")
        .form([("username", username), ("password", "password")])
        .await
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

    let refused = phone::sell(&p.ana, &bens, "k1", None, &lines).await;
    assert_eq!(phone::status(refused), 404);
    assert_eq!(phone::status(phone::close(&p.ana, &bens, 0).await), 404);
    let refused = phone::request_void(&p.ana, &sale, "wrong item").await;
    assert_eq!(phone::status(refused), 404);
    assert!(still_open(&bens).await);
    assert_eq!((count("sales").await, count("void_requests").await), (1, 0));
}

#[laravel::test]
async fn f003_as5_3_the_next_person_signs_in_with_their_own_login(app: Application) {
    let p = pos().await;
    // The shared browser never holds an attendant's session (010 FR-023).
    app.post("/login")
        .from("/login")
        .form([("username", "ana"), ("password", "password")])
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals("errors._code", "use_the_app");
    let anas = open_shift(&app, &p.ana, &p).await;
    phone::close(&p.ana, &anas, 50_000).await.unwrap();
    assert!(!still_open(&anas).await);

    let bens = open_shift(&app, &p.ben, &p).await;
    assert_eq!(bens.opened_by, p.ben.id);
    assert_ne!(bens.id, anas.id);
}

#[laravel::test]
async fn f003_as5_4_an_idle_attendant_signs_in_again(app: Application) {
    let k = kit().await;
    let p = &k.pos;
    let shift = open_shift(&app, &p.ana, p).await;
    let ana = sign_in(&app, "ana").await;
    let owner = web_sign_in(&app, "owner").await;
    api_get(&app, "/me", &ana).await.assert_ok();

    // Fourteen quiet minutes are fine; fifteen sign her out, and the shift waits for her.
    app.travel(14.minutes());
    api_get(&app, "/me", &ana).await.assert_ok();
    app.travel(15.minutes());
    api_get(&app, "/me", &ana).await.assert_status(401);
    assert!(still_open(&shift).await);
    let back = sign_in(&app, "ana").await;
    api_get(&app, "/me", &back).await.assert_ok();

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

    assert_eq!(phone::status(phone::open(&p.stranger, &p, 0).await), 404);
    let refused = phone::sell(&p.stranger, &shift, "k1", None, &lines).await;
    assert_eq!(phone::status(refused), 404);
    let refused = phone::close(&p.stranger, &shift, 0).await;
    assert_eq!(phone::status(refused), 404);
    let refused = phone::request_void(&p.stranger, &sale, "wrong item").await;
    assert_eq!(phone::status(refused), 404);
    assert!(still_open(&shift).await);
    assert_eq!(count("sales").await, 1);
}

#[laravel::test]
async fn f003_as5_2_two_devices_share_the_open_shift(app: Application) {
    let p = pos().await;
    let shift = open_shift(&app, &p.ana, &p).await;
    let laptop = web_sign_in(&app, "owner").await;
    let till = web_sign_in(&app, "owner").await;
    for (device, cookies) in [&laptop, &till].into_iter().enumerate() {
        let page = app.get(p.counter()).with_cookies_from(cookies).await;
        let page = page.assert_inertia();
        page.equals("open_shift.id", serde_json::json!(shift.id));
        let key = page
            .prop("submit_key")
            .and_then(|key| key.as_str())
            .unwrap()
            .to_owned();
        let mut form = sale_form(&key, None, &[p.line(&p.wash, 1).await]);
        form.push(("shift_id".to_owned(), shift.id.to_string()));
        app.post(p.path("/sales"))
            .with_cookies_from(cookies)
            .from(&p.counter())
            .form(form)
            .await
            .assert_redirect_to(p.counter());
        app.get(p.counter())
            .with_cookies_from(&laptop)
            .await
            .assert_inertia()
            .has_count("sales", device + 1)
            .equals("sales.0.place.attendant", "ana");
    }
}
