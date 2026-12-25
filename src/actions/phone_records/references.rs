//! The shift, sale, order, step or payment a record names: by its id when the server had confirmed it, or by the key of
//! the tablet's earlier record that made it.

use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::{Made, Refusal};
use crate::models::{
    LaterPayment, Order, Phone, QueueEntry, Sale, ServicePhotoChange, Shift, StockEntry, User,
};

#[derive(Clone, Debug)]
pub enum Reference {
    Id(Uuid),
    Key(String),
}

/// The named shift when it is the user's, open or closed.
pub(super) async fn own_shift(
    phone: &Phone,
    user: &User,
    named: &Reference,
) -> laravel::Result<Option<Shift>> {
    let shift = match named {
        Reference::Id(id) => Shift::find(*id).await?,
        Reference::Key(key) => {
            Shift::query()
                .filter(Shift::opened_phone_id.eq(phone.id))
                .filter(Shift::opened_key.eq(key.clone()))
                .first()
                .await?
        }
    };
    Ok(shift.filter(|s| s.shop_id == phone.shop_id && s.opened_by == user.id))
}

pub(super) async fn own_open_shift(
    phone: &Phone,
    user: &User,
    named: &Reference,
) -> laravel::Result<Shift> {
    own_shift(phone, user, named)
        .await?
        .filter(Shift::is_open)
        .ok_or_else(|| Refusal::conflict("no_open_shift", "_form", "Open a shift before selling."))
}

/// A sale made without the server went into the shift the tablet had open, whoever closed that shift
/// since (AS6-2).
pub(super) async fn shift_to_sell_in(
    phone: &Phone,
    user: &User,
    named: &Reference,
    made: &Made,
) -> laravel::Result<Shift> {
    if made.waited()
        && let Some(shift) = own_shift(phone, user, named).await?
    {
        return Ok(shift);
    }
    own_open_shift(phone, user, named).await
}

pub(super) async fn sale(phone: &Phone, named: &Reference) -> laravel::Result<Sale> {
    let sale = match named {
        Reference::Id(id) => Sale::find(*id).await?,
        Reference::Key(key) => Sale::recorded_on(phone.id, key).await?,
    };
    sale.filter(|s| s.shop_id == phone.shop_id).or_abort(404)
}

/// The order by its id, or by the key of its sale.
pub(crate) async fn order(phone: &Phone, named: &Reference) -> laravel::Result<Order> {
    let order = match named {
        Reference::Id(id) => Order::find(*id).await?,
        Reference::Key(_) => Order::of_sale(sale(phone, named).await?.id).await?,
    };
    order.filter(|o| o.shop_id == phone.shop_id).or_abort(404)
}

/// The entry of `order` by its id, or the first one that a record made; the entries of one record
/// are taken back together.
pub(super) async fn step(order: &Order, named: &Reference) -> laravel::Result<Uuid> {
    let entries = QueueEntry::query().filter(QueueEntry::order_id.eq(order.id));
    let entries = match named {
        Reference::Id(id) => entries.filter(QueueEntry::id.eq(*id)),
        Reference::Key(key) => entries.filter(QueueEntry::submit_key.eq(key.clone())),
    };
    let first = entries.order_by(QueueEntry::position.asc()).first().await?;
    Ok(first.or_abort(404)?.id)
}

pub(super) async fn payment(phone: &Phone, named: &Reference) -> laravel::Result<LaterPayment> {
    let payment = match named {
        Reference::Id(id) => LaterPayment::find(*id).await?,
        Reference::Key(key) => LaterPayment::recorded_on(phone.id, key).await?,
    };
    payment.filter(|p| p.shop_id == phone.shop_id).or_abort(404)
}

/// Refuses a key that another tablet or the web already used in the shop. The actions would answer
/// with that one, and this record would be counted as stored when it is not.
pub(super) async fn unused_key(phone: &Phone, key: &str) -> laravel::Result<()> {
    let sold = Sale::query()
        .filter(Sale::shop_id.eq(phone.shop_id))
        .filter(Sale::submit_key.eq(key.to_owned()))
        .exists()
        .await?;
    let entered = StockEntry::query()
        .filter(StockEntry::shop_id.eq(phone.shop_id))
        .filter(StockEntry::submit_key.eq(key.to_owned()))
        .exists()
        .await?;
    let paid = LaterPayment::query()
        .filter(LaterPayment::shop_id.eq(phone.shop_id))
        .filter(LaterPayment::submit_key.eq(key.to_owned()))
        .exists()
        .await?;
    let changed = ServicePhotoChange::known(phone.shop_id, key).await?;
    let marked = QueueEntry::known(phone.shop_id, key).await?;
    if sold || entered || paid || changed.is_some() || marked {
        return Err(Refusal::conflict(
            "key_used",
            "_form",
            "This was recorded before from another place.",
        ));
    }
    Ok(())
}
