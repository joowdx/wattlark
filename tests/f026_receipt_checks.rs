//! 026 US6: what of a receipt does not fit its payment, decided when the payment arrives (research R7,
//! R8). The app has the same examples: tests/fixtures/receipt_checks.json.

use crate::f026_common;

use app::actions::places::Place;
use app::actions::receipt_details::NewReceipt;
use app::actions::sale_payments::{NewPayment, NewPhoto};
use app::actions::{Made, sales};
use app::models::{
    PaymentMethodVersion, PaymentMethodVersionFactory, ReceiptDetail, ReceiptState, Sale,
};
use app::services::payment_rows::{PaymentRow, PaymentRows, needs_a_look};
use app::services::{receipt_checks, sales_ledger};
use app::support::{sha256_hex, shop_time, shown_account};
use f026_common::f014::f003::ledger::audit_catalogue;
use f026_common::f014::f003::method_of;
use f026_common::f014::money::by_reference;
use f026_common::f014::{Floor, floor};
use f026_common::rows;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

/// What a wash costs.
const PRICE: i64 = 6_000;
const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;
const MINE: &str = "001234567890";

fn examples() -> Value {
    serde_json::from_str(include_str!("fixtures/receipt_checks.json")).unwrap()
}

/// The shop and its method with the account [`MINE`].
struct Desk<'a> {
    floor: Floor<'a>,
    method: Uuid,
    washes: i64,
}

async fn desk(app: &Application) -> Desk<'_> {
    let floor = floor(app).await;
    let (shop, owner) = (&floor.p.shop, &floor.p.owner);
    let of_mine = |v: PaymentMethodVersionFactory| v.state(|v, _| v.number(Some(MINE)));
    let method = method_of(shop, owner, "Bank", of_mine).await.id;
    Desk {
        floor,
        method,
        washes: 1,
    }
}

impl Desk<'_> {
    /// Payment `no`, of washes sold now, whose photo said `amount` and `receipt`.
    async fn paid(&self, no: i64, amount: Option<i64>, receipt: NewReceipt) -> Sale {
        self.paid_at(no, amount, receipt, true).await
    }

    async fn paid_at(
        &self,
        no: i64,
        amount: Option<i64>,
        receipt: NewReceipt,
        certain: bool,
    ) -> Sale {
        let floor = &self.floor;
        let mut new = floor.new_sale(self.washes, 0, None);
        new.payment = by_reference(self.method, &format!("REF{no:06}"));
        if let NewPayment::Method { photo, .. } = &mut new.payment {
            *photo = Some(NewPhoto {
                sha256: sha256_hex(&no.to_be_bytes()),
                amount_minor: amount,
                receipt: Some(Box::new(receipt)),
            });
        }
        let place = Place::Shown {
            shop: floor.p.shop.id,
            shift: None,
        };
        let mut made = Made::at(floor.now());
        made.certain = certain;
        let sale = sales::record(&floor.p.owner, place, new, None, &made).await;
        floor.wait(1_000);
        sale.unwrap()
    }

    /// A receipt printed `before_ms` before now, with its time.
    fn printed(&self, before_ms: i64) -> NewReceipt {
        let at = self.floor.now() - before_ms;
        let text = shop_time::local_text(at, &self.floor.p.shop.time_zone).unwrap();
        NewReceipt {
            day: Some(text[..10].to_owned()),
            time: Some(text[11..16].to_owned()),
            ..NewReceipt::default()
        }
    }

    async fn needing_a_look(&self) -> Vec<Uuid> {
        let payments = PaymentRows::of(self.floor.p.shop.id).await.unwrap();
        let query = payments.query().filter(payments.counts());
        let rows: Vec<PaymentRow> = query.filter(needs_a_look()).get().await.unwrap();
        let mut ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
        ids.sort();
        ids
    }

    async fn row(&self, sale: &Sale) -> PaymentRow {
        let rows = rows(self.floor.p.shop.id).await;
        rows.into_iter().find(|r| r.id == sale.id).unwrap()
    }
}

fn to(account: &str) -> NewReceipt {
    NewReceipt {
        account: Some(account.to_owned()),
        ..NewReceipt::default()
    }
}

fn instapay(number: &str, day: Option<&str>) -> NewReceipt {
    NewReceipt {
        instapay: Some(number.to_owned()),
        day: day.map(str::to_owned),
        ..NewReceipt::default()
    }
}

fn sorted<const N: usize>(sales: [&Sale; N]) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
    ids.sort();
    ids
}

#[test]
fn f026_as6_3_every_example_of_an_account() {
    for e in examples()["accounts"].as_array().unwrap() {
        let (shown, method) = (e["receipt"].as_str(), e["method"].as_str());
        let fits = shown
            .zip(method)
            .and_then(|(s, m)| shown_account::fits(s, m));
        assert_eq!(fits, e["fits"].as_bool(), "{e}");
    }
}

#[test]
fn f026_as6_3_an_end_without_stars_and_an_account_with_some() {
    assert_eq!(shown_account::fits("7890", MINE), Some(true));
    assert_eq!(shown_account::fits("7891", MINE), Some(false));
    assert_eq!(shown_account::fits(MINE, "********7890"), None);
    assert_eq!(shown_account::fits("", MINE), None);
}

#[test]
fn f026_as6_2_every_example_of_a_date() {
    let examples = examples();
    let zone = examples["zone"].as_str().unwrap();
    for e in examples["dates"].as_array().unwrap() {
        let paid = shop_time::local_ms(e["paid"].as_str().unwrap(), zone).unwrap();
        // An uncertain time is not compared at all: see f026_as6_2_a_receipt_of_another_time.
        let day = e["day"].as_str().filter(|_| e["certain"] == true);
        let fits = day.and_then(|day| {
            receipt_checks::date_fits(day, e["time"].as_str(), paid, zone).unwrap()
        });
        assert_eq!(fits, e["fits"].as_bool(), "{e}");
    }
}

#[laravel::test]
async fn f026_as6_1_every_example_of_an_amount(app: Application) {
    let mut desk = desk(&app).await;
    desk.washes = 3;
    let mut differing = Vec::new();
    for (no, e) in (1..).zip(examples()["amounts"].as_array().unwrap()) {
        let receipt = NewReceipt {
            fee_minor: e["fee_minor"].as_i64(),
            ..NewReceipt::default()
        };
        let sale = desk.paid(no, e["read_minor"].as_i64(), receipt).await;
        assert_eq!(sale.total_minor, e["paid_minor"]);
        let differs = e["differs"].as_bool().unwrap();
        assert_eq!(desk.row(&sale).await.amount_differs(), differs, "{e}");
        if differs {
            differing.push(sale.id);
        }
    }
    differing.sort();
    assert_eq!(desk.needing_a_look().await, differing);
}

#[laravel::test]
async fn f026_as6_2_a_receipt_of_another_time(app: Application) {
    let desk = desk(&app).await;
    desk.paid(1, None, desk.printed(DAY)).await;
    let old = desk.paid(2, None, desk.printed(DAY + 2 * MINUTE)).await;
    let early = desk.paid(3, None, desk.printed(-17 * MINUTE)).await;
    let last_week = desk.printed(7 * DAY);
    let unsure = desk.paid_at(4, None, last_week, false).await;
    assert_eq!(desk.row(&old).await.date_fits, Some(false));
    assert_eq!(desk.row(&unsure).await.date_fits, None);
    assert_eq!(desk.needing_a_look().await, sorted([&old, &early]));
}

#[laravel::test]
async fn f026_as6_3_the_account_at_the_time_of_the_payment(app: Application) {
    let mut desk = desk(&app).await;
    let mine = desk.paid(1, None, to("********7890")).await;
    let other = desk.paid(2, None, to("********7891")).await;
    let silent = desk.paid(3, None, to("**********91")).await;
    assert_eq!(desk.row(&mine).await.account_fits, Some(true));
    assert_eq!(desk.row(&other).await.account_fits, Some(false));
    assert_eq!(desk.row(&silent).await.account_fits, None);

    // The owner changes the account: a payment is compared with the one it was made with, also when
    // it arrives after the change.
    let old = PaymentMethodVersion::find_or_fail(desk.method);
    let old = old.await.unwrap();
    let now = desk.floor.now();
    update!(PaymentMethodVersion::query().filter(PaymentMethodVersion::id.eq(old.id)) {
        superseded_ms: Some(now)
    })
    .await
    .unwrap();
    let new = create!(PaymentMethodVersion {
        shop_id: old.shop_id,
        method_id: old.method_id,
        name: old.name,
        active: true,
        asks_reference: true,
        number: Some("001234567891".to_owned()),
        from_ms: now,
        set_by: old.set_by,
    });
    let new = new.await.unwrap();
    let before = desk.paid(4, None, to("********7890")).await;
    desk.method = new.id;
    let after = desk.paid(5, None, to("********7890")).await;
    assert_eq!(desk.row(&before).await.account_fits, Some(true));
    assert_eq!(desk.row(&after).await.account_fits, Some(false));
    assert_eq!(desk.needing_a_look().await, sorted([&other, &after]));
}

#[laravel::test]
async fn f026_as6_4_every_example_of_a_state(app: Application) {
    let desk = desk(&app).await;
    let mut doubtful = Vec::new();
    for (no, e) in (1..).zip(examples()["states"].as_array().unwrap()) {
        let state: Option<ReceiptState> = serde_json::from_value(e["state"].clone()).unwrap();
        let receipt = NewReceipt {
            state,
            ..to("********7890")
        };
        let sale = desk.paid(no, None, receipt).await;
        if e["doubt"] == true {
            doubtful.push(sale.id);
        }
    }
    doubtful.sort();
    assert_eq!(desk.needing_a_look().await, doubtful);
}

#[laravel::test]
async fn f026_as6_5_the_same_instapay_number(app: Application) {
    let desk = desk(&app).await;
    let today = desk.printed(0).day;
    let yesterday = desk.printed(DAY).day;
    let (today, yesterday) = (today.as_deref(), yesterday.as_deref());
    let one = desk.paid(1, None, instapay("305917", today)).await;
    assert!(desk.needing_a_look().await.is_empty());
    let same = desk.paid(2, None, instapay("0012 305917", today)).await;
    assert_eq!(desk.row(&one).await.twin_id, Some(same.id));
    assert_eq!(desk.row(&same).await.twin_id, Some(one.id));
    assert_eq!(desk.needing_a_look().await, sorted([&one, &same]));
    // Of another day it is another payment; without a day it may be the same.
    desk.paid(3, None, instapay("204615", today)).await;
    desk.paid(4, None, instapay("204615", yesterday)).await;
    assert_eq!(desk.needing_a_look().await, sorted([&one, &same]));
    let undated = desk.paid(5, None, instapay("305917", None)).await;
    assert_eq!(desk.needing_a_look().await, sorted([&one, &same, &undated]));
}

#[laravel::test]
async fn f026_as6_5_the_other_is_undone(app: Application) {
    let desk = desk(&app).await;
    let floor = &desk.floor;
    let one = desk.paid(1, None, instapay("305917", None)).await;
    let order = floor.sell_later(None, 1, 0).await;
    let shift = floor.opens(&floor.p.ana).await;
    let mut paid = by_reference(desk.method, "REF000002");
    if let NewPayment::Method { photo, .. } = &mut paid {
        *photo = Some(NewPhoto {
            sha256: sha256_hex(b"2"),
            amount_minor: None,
            receipt: Some(Box::new(instapay("305917", None))),
        });
    }
    let later = floor.takes(&floor.p.ana, &shift, &order, paid).await;
    let later = later.unwrap();
    let mut both = vec![one.id, later.id];
    both.sort();
    assert_eq!(desk.needing_a_look().await, both);
    assert_eq!(desk.row(&one).await.twin_id, Some(later.id));
    floor.undoes(&later).await;
    assert!(desk.needing_a_look().await.is_empty());
    assert_eq!(desk.row(&one).await.twin_id, None);
}

/// All reasons at once, and still stored.
#[laravel::test]
async fn f026_as6_6_none_is_refused(app: Application) {
    let mut desk = desk(&app).await;
    desk.method = desk.floor.p.gcash.id;
    audit_catalogue(&desk.floor.p.owner, &desk.floor.p.shop).await;
    let wrong = |desk: &Desk<'_>| NewReceipt {
        instapay: Some("305917".to_owned()),
        account: Some("0918***0123".to_owned()),
        state: Some(ReceiptState::Failed),
        ..desk.printed(7 * DAY)
    };
    let one = desk.paid(1, Some(1), wrong(&desk)).await;
    let two = desk.paid(2, Some(1), wrong(&desk)).await;
    let row = desk.row(&one).await;
    assert!(row.amount_differs());
    assert_eq!(
        (row.account_fits, row.date_fits),
        (Some(false), Some(false))
    );
    assert_eq!(row.state, Some(ReceiptState::Failed));
    assert_eq!(row.twin_id, Some(two.id));
    assert_eq!(desk.needing_a_look().await, sorted([&one, &two]));
    let detail = ReceiptDetail::query().filter(ReceiptDetail::sale_id.eq(one.id));
    let told = sales_ledger::receipt_data(&detail.first_or_fail().await.unwrap());
    assert_eq!(told["account_fits"], false);
    assert_eq!(told["date_fits"], false);
    assert_eq!(sales_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f026_sc006_thirty_receipts_that_fit_and_each_reason(app: Application) {
    let desk = desk(&app).await;
    let accounts = [
        MINE,
        "1234567890",
        "0012-3456-7890",
        "********7890",
        "0012****7890",
        "********90",
    ];
    let fees = [None, Some(0), Some(1_000), Some(1_500), Some(2_500)];
    let mut no = 0;
    for (at, account) in accounts.iter().enumerate() {
        for (of, fee) in fees.iter().enumerate() {
            no += 1;
            let mut receipt = desk.printed([0, MINUTE, 90 * MINUTE, DAY, -14 * MINUTE][of]);
            if at % 3 == 1 {
                receipt.time = None;
            }
            if receipt.time.is_none() && of == 4 {
                receipt.day = None;
            }
            receipt.account = Some((*account).to_owned());
            receipt.fee_minor = *fee;
            receipt.instapay = Some(format!("{:06}", 100_000 + no));
            receipt.state = (at % 2 == 0).then_some(ReceiptState::Complete);
            let read = PRICE + if at % 2 == 0 { fee.unwrap_or(0) } else { 0 };
            desk.paid(no, Some(read), receipt).await;
        }
    }
    assert_eq!(no, 30);
    assert!(desk.needing_a_look().await.is_empty());

    let failed = NewReceipt {
        state: Some(ReceiptState::Failed),
        ..NewReceipt::default()
    };
    let amount = desk.paid(31, Some(1), NewReceipt::default()).await;
    let date = desk.paid(32, None, desk.printed(7 * DAY)).await;
    let account = desk.paid(33, None, to("********7891")).await;
    let state = desk.paid(34, None, failed).await;
    let one = desk.paid(35, None, instapay("999999", None)).await;
    let same = desk.paid(36, None, instapay("999999", None)).await;
    assert_eq!(
        desk.needing_a_look().await,
        sorted([&amount, &date, &account, &state, &one, &same])
    );
}
