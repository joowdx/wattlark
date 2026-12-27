//! Taking the money of an order that was to be paid later (014 US8, research R10), in the shift that
//! takes it. Its sales are never changed.

use laravel::db;
use laravel::str::Uuid;

use super::places::Place;
use super::queue_entries::Submission;
use super::queue_steps::{self, NamedThing};
use super::sale_payments::NewPayment;
use super::{Made, order_payments};
use crate::models::{LaterPayment, Order, User};
use crate::services::queue_news;
use crate::support::transaction;

#[derive(Clone)]
pub struct NewLaterPayment {
    pub submit_key: String,
    pub payment: NewPayment,
    /// The sales of the order that it pays; None for all that are owed (024).
    pub sales: Option<Vec<Uuid>>,
    /// What was shown as owed.
    pub shown_minor: Option<i64>,
    /// The clothes are given to the customer in the same save.
    pub release: bool,
    /// What is given; None for everything that is left (028).
    pub things: Option<Vec<NamedThing>>,
}

/// Stores the payment of `order` once per `submit_key`; the row that the others are with, when it pays
/// several sales. `phone` is the tablet it came from; None on the web.
pub async fn take(
    actor: &User,
    order: &Order,
    place: Place<'_>,
    new: NewLaterPayment,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<LaterPayment> {
    if let Some(payment) = known(order.shop_id, &new.submit_key).await? {
        return Ok(payment);
    }
    let taken = transaction::write(async || {
        let by = Submission {
            user: actor.id,
            key: &new.submit_key,
            phone,
            made,
        };
        let payment = order_payments::store(order, place, &new, &by).await?;
        if new.release {
            queue_steps::release(actor, order, new.things.clone(), by).await?;
        }
        queue_news::after_save(order).await?;
        Ok(payment)
    })
    .await;
    match taken {
        // The same key won a race with this request: answer with the stored payment.
        Err(error) if db::is_unique_violation(&error) => {
            known(order.shop_id, &new.submit_key).await?.ok_or(error)
        }
        other => other,
    }
}

async fn known(shop: Uuid, key: &str) -> laravel::Result<Option<LaterPayment>> {
    LaterPayment::query()
        .filter(LaterPayment::shop_id.eq(shop))
        .filter(LaterPayment::submit_key.eq(key.to_owned()))
        .first()
        .await
}
