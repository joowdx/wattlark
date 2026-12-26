//! One payment for all that is owed for an order (024 US8, research R9): a row for the whole total of
//! each of its sales that it pays. The first row is the payment as it was made; the others name it.

use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;

use super::later_payments::NewLaterPayment;
use super::places::{Entering, Place};
use super::queue_entries::Submission;
use super::sale_payments::{self, NewPayment, Paid};
use super::{Made, Refusal, receipt_details};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, LaterPayment, NewAuditEntry, Order, Payment,
    ReceiptDetail, Sale, Shift, Shop, VoidHistory,
};
use crate::services::sales_ledger;
use crate::support::sha256_hex;

/// Stores the rows, inside the caller's transaction; returns the first.
pub(super) async fn store(
    order: &Order,
    place: Place<'_>,
    new: &NewLaterPayment,
    by: &Submission<'_>,
) -> laravel::Result<LaterPayment> {
    let shop = Shop::find(order.shop_id).await?.or_abort(404)?;
    let sales = sales_to_pay(order, new, by.made).await?;
    if matches!(new.payment, NewPayment::Later) {
        return Err(Refusal::invalid("payment", "Pick how it is paid."));
    }
    let shift = place.shift_for(Entering::Payment, by.made).await?;
    let mut paid = sale_payments::check(&shop, &new.payment, by.made).await?;
    let receipt = paid.receipt.take();
    let mut sales = sales.iter();
    let first = sales.next().or_abort(404)?;
    let first = insert(first, shift.as_ref(), &paid, None, by).await?;
    let kept = receipt_details::Paid {
        shop: shop.id,
        sale: first.sale_id,
        later: Some(first.id),
    };
    let receipt = receipt_details::keep(kept, receipt).await?;
    tell(&first, receipt, by).await?;
    for sale in sales {
        let payment = insert(sale, shift.as_ref(), &paid, Some(&first), by).await?;
        tell(&payment, None, by).await?;
    }
    Ok(first)
}

/// A sale of the order and what it needs.
struct Payable {
    sale: Sale,
    voided_ms: Option<i64>,
    paid: bool,
}

impl Payable {
    fn owed(&self) -> bool {
        self.sale.payment == Payment::Later && self.voided_ms.is_none() && !self.paid
    }

    /// What was taken without the server is kept, also when it was paid already (014 research R11) or
    /// its sale was voided after that.
    fn refuse_unless_owed(&self, made: &Made) -> laravel::Result<()> {
        let refuse = |code, message| {
            let status = StatusCode::CONFLICT;
            Err(Refusal::error(status, code, None, message))
        };
        if self
            .voided_ms
            .is_some_and(|ms| !made.waited() || ms <= made.ms)
        {
            return refuse("voided", "The sale of this order was voided.");
        }
        if self.sale.payment != Payment::Later || (self.paid && !made.waited()) {
            return refuse("already_paid", "This order was already paid.");
        }
        Ok(())
    }
}

/// The sales of `order` that are paid, the first one made first: those `named`, or all that are owed.
/// An attendant who waits, and the owner, pay exactly what is owed now.
async fn sales_to_pay(
    order: &Order,
    new: &NewLaterPayment,
    made: &Made,
) -> laravel::Result<Vec<Sale>> {
    let mut all = payable(order).await?;
    if all.iter().all(|p| p.sale.payment != Payment::Later) && new.shown_minor.is_some() {
        return Err(not_what_is_owed());
    }
    let owed = all.iter().filter(|p| p.owed()).count();
    match &new.sales {
        Some(named) => {
            if named.iter().any(|id| all.iter().all(|p| p.sale.id != *id)) {
                return Err(laravel::abort(404));
            }
            all.retain(|p| named.contains(&p.sale.id));
        }
        // With nothing owed, its sales say why.
        None if owed > 0 => all.retain(Payable::owed),
        None => {}
    }
    let total: i64 = all.iter().map(|p| p.sale.total_minor).sum();
    let other = new.shown_minor.is_some_and(|shown| shown != total);
    if other && (new.sales.is_some() || owed > 0) {
        return Err(not_what_is_owed());
    }
    for payable in &all {
        payable.refuse_unless_owed(made)?;
    }
    if !made.waited() && owed > all.len() {
        return Err(not_what_is_owed());
    }
    Ok(all.into_iter().map(|p| p.sale).collect())
}

async fn payable(order: &Order) -> laravel::Result<Vec<Payable>> {
    let ids = order.sales().await?;
    let mut sales = Sale::query()
        .filter(Sale::id.is_in(ids.iter().copied()))
        .get()
        .await?;
    sales.sort_by_key(|s| (s.id != order.sale_id, s.ts_ms, s.arrived_ms, s.id));
    let voids = VoidHistory::of(&ids).await?;
    let paid = LaterPayment::counted(ids).await?;
    let payable = sales.into_iter().map(|sale| Payable {
        voided_ms: voids.get(&sale.id).and_then(VoidHistory::approved_ms),
        paid: paid.contains_key(&sale.id),
        sale,
    });
    Ok(payable.collect())
}

fn not_what_is_owed() -> laravel::Error {
    Refusal::invalid("amount_minor", "This is not what is owed for the order.")
}

/// The row of `sale`. One `with` the first has none of what belongs to
/// the receipt.
async fn insert(
    sale: &Sale,
    shift: Option<&Shift>,
    paid: &Paid,
    with: Option<&LaterPayment>,
    by: &Submission<'_>,
) -> laravel::Result<LaterPayment> {
    let made = by.made;
    let receipt = with.is_none().then_some(paid);
    create!(LaterPayment {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        shift_id: shift.map(|s| s.id),
        payment: paid.payment,
        payment_version_id: paid.version_id,
        payment_ref: receipt.and_then(|p| p.reference.clone()),
        ref_source: receipt.and_then(|p| p.ref_source),
        ref_read: receipt.and_then(|p| p.ref_read.clone()),
        photo_sha256: receipt.and_then(|p| p.photo_sha256.clone()),
        amount_read_minor: receipt.and_then(|p| p.amount_read_minor),
        amount_minor: sale.total_minor,
        user_id: by.user,
        ts_ms: made.ms,
        arrived_ms: made.arrived_ms,
        time_certain: made.certain,
        phone_id: by.phone,
        submit_key: match with {
            Some(_) => sha256_hex(format!("{}:{}", by.key, sale.id).as_bytes()),
            None => by.key.to_owned(),
        },
        with_id: with.map(|first| first.id),
    })
    .await
}

/// Writes the entry of `payment` in the history, with what was read from its receipt.
async fn tell(
    payment: &LaterPayment,
    receipt: Option<ReceiptDetail>,
    by: &Submission<'_>,
) -> laravel::Result<()> {
    let made = by.made;
    let mut data = sales_ledger::payment_data(payment);
    if let Some(receipt) = &receipt {
        data["receipt"] = sales_ledger::receipt_data(receipt);
    }
    made.stamp(&mut data);
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(by.user)),
        shop: Some(payment.shop_id),
        entity: AuditEntity::Payment,
        entity_id: payment.id,
        action: AuditAction::Record,
        data,
    })
    .await?;
    Ok(())
}
