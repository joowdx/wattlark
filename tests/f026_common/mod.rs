//! What the tests of 026 share.
#![allow(dead_code)]

pub mod old_shop;
pub mod page;
pub mod receipts;

#[path = "../f014_common/mod.rs"]
pub mod f014;

use app::models::{LaterPayment, ReceiptDetail, ReceivedEntry, Sale, User};
use app::services::payment_rows::{PaymentRow, PaymentRows, newest_first};
use laravel::model::create;
use laravel::str::Uuid;

/// All payments of `shop`, the newest first.
pub async fn rows(shop: Uuid) -> Vec<PaymentRow> {
    let payments = PaymentRows::of(shop).await.unwrap();
    newest_first(payments.query()).get().await.unwrap()
}

pub fn ids(rows: &[PaymentRow]) -> Vec<Uuid> {
    rows.iter().map(|r| r.id).collect()
}

/// A payment to write details or a tick for, straight into the table.
#[derive(Clone, Copy, Debug)]
pub struct Paid {
    pub shop: Uuid,
    pub sale: Uuid,
    pub later: Option<Uuid>,
}

impl From<&Sale> for Paid {
    fn from(sale: &Sale) -> Self {
        Self {
            shop: sale.shop_id,
            sale: sale.id,
            later: None,
        }
    }
}

impl From<&LaterPayment> for Paid {
    fn from(payment: &LaterPayment) -> Self {
        Self {
            shop: payment.shop_id,
            sale: payment.sale_id,
            later: Some(payment.id),
        }
    }
}

impl Paid {
    /// What was read from its receipt: an InstaPay number and the day.
    pub async fn says(self, instapay: &str, day: Option<&str>) -> ReceiptDetail {
        let key = &instapay[instapay.len().saturating_sub(6)..];
        create!(ReceiptDetail {
            id: laravel::str::uuid7(),
            shop_id: self.shop,
            sale_id: self.sale,
            payment_id: self.later,
            instapay: instapay.to_owned(),
            instapay_key: key.to_owned(),
            read_day: day.map(str::to_owned),
        })
        .await
        .unwrap()
    }

    pub async fn ticked(self, owner: &User, received: bool, ts_ms: i64) -> ReceivedEntry {
        create!(ReceivedEntry {
            id: laravel::str::uuid7(),
            shop_id: self.shop,
            sale_id: self.sale,
            payment_id: self.later,
            received,
            user_id: owner.id,
            ts_ms,
        })
        .await
        .unwrap()
    }
}
