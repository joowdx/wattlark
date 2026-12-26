//! Taking the money of a sale that was to be paid later (014 US8, research R10): one new entry for
//! its whole total, in the shift that takes it. The sale is never changed.

use laravel::db;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::places::{Entering, Place};
use super::queue_entries::Submission;
use super::sale_payments::{self, NewPayment, Paid};
use super::{Made, Refusal, queue_steps, receipt_details};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, LaterPayment, NewAuditEntry, Order, Payment, Sale, Shift,
    Shop, User, VoidHistory,
};
use crate::services::{queue_news, sales_ledger};
use crate::support::transaction;

#[derive(Clone)]
pub struct NewLaterPayment {
    pub submit_key: String,
    pub payment: NewPayment,
    /// What the tablet showed as owed; None on the web, which shows it with the order.
    pub shown_minor: Option<i64>,
    /// The clothes are given to the customer in the same save.
    pub release: bool,
}

/// Stores the payment of `order` once per `submit_key`. `phone` is the tablet it came from; None on
/// the web.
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
        let payment = store(actor, order, place, &new, phone, made).await?;
        if new.release {
            let by = Submission {
                user: actor.id,
                key: &new.submit_key,
                phone,
                made,
            };
            queue_steps::release(actor, order, by).await?;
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

async fn store(
    actor: &User,
    order: &Order,
    place: Place<'_>,
    new: &NewLaterPayment,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<LaterPayment> {
    let shop = Shop::find(order.shop_id).await?.or_abort(404)?;
    let sale = Sale::find(order.sale_id).await?.or_abort(404)?;
    let owed = (sale.payment == Payment::Later).then_some(sale.total_minor);
    if new.shown_minor.is_some() && new.shown_minor != owed {
        let message = "This is not what is owed for the order.";
        return Err(Refusal::invalid("amount_minor", message));
    }
    refuse_unless_owed(&sale, made).await?;
    if matches!(new.payment, NewPayment::Later) {
        return Err(Refusal::invalid("payment", "Pick how it is paid."));
    }
    let shift = place.shift_for(Entering::Payment, made).await?;
    let mut paid = sale_payments::check(&shop, &new.payment, made).await?;
    let receipt = paid.receipt.take();
    let payment = insert(actor, &sale, shift, paid, &new.submit_key, phone, made).await?;
    let kept = receipt_details::Paid {
        shop: shop.id,
        sale: sale.id,
        later: Some(payment.id),
    };
    let mut data = sales_ledger::payment_data(&payment);
    if let Some(receipt) = receipt_details::keep(kept, receipt).await? {
        data["receipt"] = sales_ledger::receipt_data(&receipt);
    }
    made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(actor.id)),
        shop: Some(shop.id),
        entity: AuditEntity::Payment,
        entity_id: payment.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    Ok(payment)
}

async fn insert(
    actor: &User,
    sale: &Sale,
    shift: Option<Shift>,
    paid: Paid,
    submit_key: &str,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<LaterPayment> {
    create!(LaterPayment {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        shift_id: shift.map(|s| s.id),
        payment: paid.payment,
        payment_version_id: paid.version_id,
        payment_ref: paid.reference,
        ref_source: paid.ref_source,
        ref_read: paid.ref_read,
        photo_sha256: paid.photo_sha256,
        amount_read_minor: paid.amount_read_minor,
        amount_minor: sale.total_minor,
        user_id: actor.id,
        ts_ms: made.ms,
        arrived_ms: made.arrived_ms,
        time_certain: made.certain,
        phone_id: phone,
        submit_key: submit_key.to_owned(),
    })
    .await
}

/// What was taken without the server is kept, also when it was paid already (research R11) or its
/// sale was voided after that.
async fn refuse_unless_owed(sale: &Sale, made: &Made) -> laravel::Result<()> {
    let refuse = |code, message| {
        let status = StatusCode::CONFLICT;
        Err(Refusal::error(status, code, None, message))
    };
    let voids = VoidHistory::of(&[sale.id]).await?;
    let voided = voids.get(&sale.id).and_then(VoidHistory::approved_ms);
    if voided.is_some_and(|ms| !made.waited() || ms <= made.ms) {
        return refuse("voided", "The sale of this order was voided.");
    }
    let paid = !made.waited()
        && LaterPayment::counted([sale.id])
            .await?
            .contains_key(&sale.id);
    if sale.payment != Payment::Later || paid {
        return refuse("already_paid", "This order was already paid.");
    }
    Ok(())
}
