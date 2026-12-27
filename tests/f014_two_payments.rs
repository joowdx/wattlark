//! 014 AS8-12: two tablets with no connection took the money of one order. The first one made pays
//! it, in whichever order they arrive; the other counts nowhere and stays to be checked.

use crate::f014_common;

use app::models::{LaterPayment, Order, Shift};
use f014_common::*;
use laravel::testing::prelude::*;

struct Two {
    order: Order,
    anas: Shift,
    bens: Shift,
    /// Made first, by Ana.
    first: LaterPayment,
    /// Made a minute later, by Ben.
    second: LaterPayment,
}

async fn two(f: &Floor<'_>, first_arrives_first: bool) -> Two {
    let anas = f.opens(&f.p.ana).await;
    let bens = f.opens_offline(&f.p.ben).await;
    let order = f.sold_later_by(&f.p.ana, &anas, 1).await;
    let made = f.now();
    f.wait(10 * MIN);
    let ana = async || f.took_offline(&f.p.ana, &anas, &order, made).await;
    let ben = async || f.took_offline(&f.p.ben, &bens, &order, made + MIN).await;
    let (first, second) = if first_arrives_first {
        let first = ana().await;
        (first, ben().await)
    } else {
        let second = ben().await;
        (ana().await, second)
    };
    Two {
        order,
        anas,
        bens,
        first,
        second,
    }
}

async fn expected(f: &Floor<'_>, shift: &Shift) -> i64 {
    let page = f.shift_page(shift).await;
    page.prop("shift.expected.minor").unwrap().as_i64().unwrap()
}

async fn the_first_made_pays(f: &Floor<'_>, two: &Two) {
    assert_eq!(expected(f, &two.anas).await, 56_000);
    assert_eq!(expected(f, &two.bens).await, 50_000);
    let page = f.owner_opens(&format!("/orders/{}", two.order.id)).await;
    page.equals("sale.owed", false)
        .equals("sale.payments.0.id", serde_json::json!(two.first.id))
        .equals("sale.payments.0.state", "counted")
        .equals("sale.payments.1.id", serde_json::json!(two.second.id))
        .equals("sale.payments.1.state", "double")
        .equals("sale.payments.1.can_undo", true);
    // It stays in the shift's list, with its mark.
    f.shift_page(&two.bens)
        .await
        .equals("earlier.0.payment.state", "double");
}

#[laravel::test]
async fn f014_as8_12_the_first_made_pays_when_it_arrives_first(app: Application) {
    let f = floor(&app).await;
    let two = two(&f, true).await;
    the_first_made_pays(&f, &two).await;
}

#[laravel::test]
async fn f014_as8_12_the_first_made_pays_when_it_arrives_last(app: Application) {
    let f = floor(&app).await;
    let two = two(&f, false).await;
    the_first_made_pays(&f, &two).await;
}

#[laravel::test]
async fn f014_as8_12_undoing_the_first_makes_the_other_count(app: Application) {
    let f = floor(&app).await;
    let two = two(&f, true).await;
    f.undoes(&two.first).await;
    assert_eq!(expected(&f, &two.anas).await, 50_000);
    assert_eq!(expected(&f, &two.bens).await, 56_000);
    let page = f.owner_opens(&format!("/orders/{}", two.order.id)).await;
    page.equals("sale.owed", false)
        .equals("sale.payments.1.state", "counted");
}

#[laravel::test]
async fn f014_as8_12_undoing_the_other_leaves_the_first(app: Application) {
    let f = floor(&app).await;
    let two = two(&f, true).await;
    f.undoes(&two.second).await;
    assert_eq!(expected(&f, &two.anas).await, 56_000);
    assert_eq!(expected(&f, &two.bens).await, 50_000);
}
