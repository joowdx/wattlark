//! 015 US2 on the server: the web counter's picture of a code, with the total in it when the
//! code takes one.

mod f003_common;
mod f015_common;
mod f015_owner;

use app::models::PaymentMethodVersion;
use app::support::Money;
use app::support::payment_qr::PaymentCode;
use f003_common::*;
use f015_common::*;
use f015_owner::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn code_url(method: &PaymentMethodVersion, amount: &str) -> String {
    format!("/payment-methods/{}/code{amount}", method.method_id)
}

/// A method with the business example code, with the answer of its try-out.
async fn method(app: &Application, p: &Pos, takes_amount: bool) -> PaymentMethodVersion {
    let method = add_code(app, p, "Maya", &example(BUSINESS).content).await;
    answer(app, p, &method, takes_amount).await;
    method
}

async fn svg(app: &Application, p: &Pos, url: String) -> String {
    let response = app.get(url).acting_as(&p.owner).await;
    response
        .assert_ok()
        .assert_header("content-type", "image/svg+xml")
        .assert_header("cache-control", "no-store");
    response.text()
}

#[laravel::test]
async fn f015_as2_1_the_code_has_the_total(app: Application) {
    let p = pos().await;
    let method = method(&app, &p, true).await;
    for (amount, expected) in &example(BUSINESS).with_amount {
        let url = code_url(&method, &format!("?amount_minor={amount}"));
        assert_eq!(read_back(&svg(&app, &p, url).await), *expected, "{amount}");
    }
}

#[laravel::test]
async fn f015_as2_2_only_the_amount_differs_from_the_owners_code(app: Application) {
    let p = pos().await;
    let method = method(&app, &p, true).await;
    let url = code_url(&method, "?amount_minor=14000");
    let shown = PaymentCode::read(&read_back(&svg(&app, &p, url).await));
    // A code with an amount is for one payment, so the shop itself would refuse it.
    assert!(shown.is_err());
    let plain = svg(&app, &p, code_url(&method, "")).await;
    assert_eq!(read_back(&plain), example(BUSINESS).content);
}

#[laravel::test]
async fn f015_as2_9_a_code_without_an_amount_is_shown_as_it_is(app: Application) {
    let p = pos().await;
    let method = method(&app, &p, false).await;
    let url = code_url(&method, "?amount_minor=14000");
    assert_eq!(
        read_back(&svg(&app, &p, url).await),
        example(BUSINESS).content
    );
}

/// 1,000 different totals up to ₱100,000.00: a scanner reads the exact amount from each.
#[laravel::test]
async fn f015_sc003_a_scanner_reads_the_exact_total(_app: Application) {
    let code = PaymentCode::read(&example(BUSINESS).content).unwrap();
    let totals: Vec<i64> = (0..1_000).map(|n| 1 + n * 9_973 % 10_000_000).collect();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    std::thread::scope(|scope| {
        for part in totals.chunks(totals.len().div_ceil(threads)) {
            let code = &code;
            scope.spawn(move || {
                for total in part {
                    let text = code.with_amount(Money(*total)).unwrap();
                    let amount = format!("{}.{:02}", total / 100, total % 100);
                    let field = format!("54{:02}{amount}", amount.len());
                    let scanned = read_back(&app::support::payment_qr::drawing::svg(&text));
                    assert_eq!(scanned, text);
                    assert!(scanned.contains(&field), "{amount} is not in {scanned}");
                }
            });
        }
    });
}

/// FR-015 and FR-016 (research R9): the shop's own look, dark on white, with an edge of a tenth of
/// the picture on every side, and a mark that covers no more than a twentieth of the code.
#[laravel::test]
async fn f015_the_code_is_drawn_in_the_shops_look(app: Application) {
    let p = pos().await;
    let method = method(&app, &p, true).await;
    let svg = svg(&app, &p, code_url(&method, "?amount_minor=14000")).await;
    for color in ["#fff", "#04210f", "#16a34a", "#4ade80"] {
        assert!(svg.contains(color), "{color} is missing");
    }
    assert!(!svg.contains("<image") && !svg.contains("<text"));

    let picture = rendered(&svg);
    let edge = RENDERED / 10;
    let inside = edge - 1..=RENDERED - edge;
    for (x, y, shade) in picture.enumerate_pixels() {
        let in_edge = !inside.contains(&x) || !inside.contains(&y);
        assert!(!in_edge || shade.0[0] == 255, "something is at {x}, {y}");
    }
    let side = f64::from(RENDERED) * 0.8;
    let mark = picture
        .pixels()
        .filter(|shade| (182..=186).contains(&shade.0[0]));
    assert!(
        mark.count() as f64 <= side * side / 20.0,
        "the mark is too large"
    );
}

#[laravel::test]
async fn f015_a_method_without_a_code_has_no_picture(app: Application) {
    let p = pos().await;
    for amount in ["", "?amount_minor=14000"] {
        app.get(code_url(&p.gcash, amount))
            .acting_as(&p.owner)
            .await
            .assert_not_found();
    }
}

#[laravel::test]
async fn f015_a_total_that_cannot_be_paid_has_no_picture(app: Application) {
    let p = pos().await;
    let method = method(&app, &p, true).await;
    for amount in ["0", "-100"] {
        let url = code_url(&method, &format!("?amount_minor={amount}"));
        app.get(url).acting_as(&p.owner).await.assert_not_found();
    }
}

/// Showing a code is not a payment: nothing is recorded, whatever the customer then does.
#[laravel::test]
async fn f015_showing_a_code_records_nothing(app: Application) {
    let p = pos().await;
    let method = method(&app, &p, true).await;
    let (sales, entries) = (count("sales").await, count("audit_log").await);
    svg(&app, &p, code_url(&method, "?amount_minor=14000")).await;
    assert_eq!(count("sales").await, sales);
    assert_eq!(count("audit_log").await, entries);
}

/// AS2-9: the Counter knows whom a method's code pays and whether it takes the amount.
#[laravel::test]
async fn f015_as2_9_the_counter_knows_the_code_of_a_method(app: Application) {
    let p = pos().await;
    method(&app, &p, true).await;
    let page = app.get(p.counter()).acting_as(&p.owner).await;
    let page = page.assert_inertia();
    page.equals("methods.1.name", "Maya").equals(
        "methods.1.code",
        json!({
            "account_name": example(BUSINESS).account_name,
            "full_name": null,
            "takes_amount": true,
        }),
    );
}
