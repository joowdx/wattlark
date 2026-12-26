//! The payments of a sale. One that paid several sales of an order is with each of them (024 research R9).

use std::collections::HashMap;

use laravel::str::Uuid;

use super::{MoneyResource, PaymentResource};
use crate::models::{LaterPayment, Payments, Shop, User};
use crate::services::payment_rows::{PaymentRows, one_of};
use crate::support::Money;

/// The row of a later payment that paid one sale.
#[derive(Clone, Debug)]
pub struct Share {
    pub id: Uuid,
    pub key: String,
    pub amount: MoneyResource,
}

impl PaymentResource {
    /// By sale, every payment made for each of `sales`, the first made first.
    pub(super) async fn of_sales(
        sales: Vec<Uuid>,
        viewer: &User,
        shop: &Shop,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let all = PaymentRows::of(shop.id).await?;
        let later = Payments::of(sales.iter().copied()).await?;
        let mut shares: HashMap<Uuid, Vec<(&LaterPayment, bool)>> = HashMap::new();
        for made in later.values() {
            let counted = made.counted().map(|p| p.id);
            for (row, _) in &made.0 {
                let share = (row, counted == Some(row.id));
                shares.entry(row.undone_by()).or_default().push(share);
            }
        }
        // A sale that was paid at once is its own payment.
        let ids = shares.keys().copied().chain(sales);
        let query = all.query().filter(one_of(ids));
        let query = query.order_by("ts_ms").order_by("arrived_ms");
        let rows = query.order_by("id").get().await?;
        let mut by_sale: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for payment in Self::many(rows, &all, viewer, shop).await? {
            let Some(shares) = shares.get(&payment.id) else {
                by_sale.entry(payment.sale_id).or_default().push(payment);
                continue;
            };
            for (row, pays) in shares {
                let mut payment = payment.clone();
                payment.pays = *pays;
                payment.share = Some(Share {
                    id: row.id,
                    key: row.submit_key.clone(),
                    amount: MoneyResource::new(Money(row.amount_minor), &shop.currency),
                });
                by_sale.entry(row.sale_id).or_default().push(payment);
            }
        }
        Ok(by_sale)
    }

    /// Of the later payments, the one with the row `id`.
    pub(super) fn has_row(&self, id: Uuid) -> bool {
        self.share.as_ref().is_some_and(|share| share.id == id)
    }

    /// Only what the sale got that it is listed with, for figures that add up by sale.
    pub(super) fn for_its_sale(self) -> Self {
        match self.share.clone() {
            Some(Share { id, key, amount }) => Self {
                id,
                key,
                amount,
                ..self
            },
            None => self,
        }
    }
}
