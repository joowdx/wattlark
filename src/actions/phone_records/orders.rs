//! Records about an order (014, 021 contracts/attendant-api.md): the steps marked on it, its name, the
//! money taken for it, and the changes of its photos.

use laravel::str::Uuid;

use super::{Reference, references};
use crate::actions::later_payments::{self, NewLaterPayment};
use crate::actions::photo_changes::{self, NewPhotoChange};
use crate::actions::places::Place;
use crate::actions::queue_steps::{self, NamedThing, NewStep, NewSteps};
use crate::actions::{Made, Refusal, order_names, payment_undos};
use crate::models::{LaterPaymentPolicy, Phone, User};

#[derive(Clone)]
pub struct NewMarks {
    pub submit_key: String,
    pub order: Reference,
    /// The last entry the tablet showed for the order.
    pub after: Option<Uuid>,
    pub marks: Marks,
}

#[derive(Clone)]
pub enum Marks {
    Steps(Vec<NewStep>),
    Undo {
        undoes: Reference,
        reason: Option<String>,
        /// Only these of a step of a queue (028).
        things: Option<Vec<NamedThing>>,
    },
    /// The customer's name, which comes beside the record; None when none came or it was deleted.
    Named(Option<String>),
}

pub(super) async fn mark(
    phone: &Phone,
    user: &User,
    new: NewMarks,
    made: &Made,
) -> laravel::Result<()> {
    references::unused_key(phone, &new.submit_key).await?;
    let order = references::order(phone, &new.order).await?;
    let from = Some(phone.id);
    let steps = match new.marks {
        Marks::Steps(steps) => steps,
        Marks::Undo {
            undoes,
            reason,
            things,
        } => vec![NewStep::Undo {
            undoes: references::step(&order, &undoes).await?,
            reason,
            things,
        }],
        Marks::Named(None) => return Err(Refusal::invalid("name", "The name is missing.")),
        Marks::Named(name) => {
            return order_names::change(user, &order, &new.submit_key, name, from, made).await;
        }
    };
    let steps = NewSteps {
        submit_key: new.submit_key,
        after: new.after,
        steps,
    };
    queue_steps::mark(user, &order, steps, from, made).await?;
    Ok(())
}

/// The order that a payment names, and the sales of it.
#[derive(Clone, Copy)]
pub(super) struct PaidFor<'a> {
    pub order: &'a Reference,
    /// The first one when empty.
    pub sales: &'a [Reference],
}

/// Takes the money into the shift it names, as a sale's.
pub(super) async fn pay(
    phone: &Phone,
    user: &User,
    named: PaidFor<'_>,
    shift: &Reference,
    mut payment: NewLaterPayment,
    made: &Made,
) -> laravel::Result<()> {
    references::unused_key(phone, &payment.submit_key).await?;
    let order = references::order(phone, named.order).await?;
    let mut sales = Vec::with_capacity(named.sales.len());
    for sale in named.sales {
        sales.push(references::sale(phone, sale).await?.id);
    }
    if sales.is_empty() {
        sales.push(order.sale_id);
    }
    payment.sales = Some(sales);
    let shift = references::shift_to_sell_in(phone, user, shift, made).await?;
    let place = Place::Shift(&shift);
    later_payments::take(user, &order, place, payment, Some(phone.id), made).await?;
    Ok(())
}

pub(super) async fn undo_payment(
    phone: &Phone,
    user: &User,
    payment: &Reference,
    reason: &str,
    made: &Made,
) -> laravel::Result<()> {
    let payment = references::payment(phone, payment).await?;
    let allowed = LaterPaymentPolicy::request_undo(user, &payment).await?;
    if !made.waited() && !allowed.allowed() {
        return Err(laravel::abort(404));
    }
    payment_undos::request(user, &payment, reason, Some(phone.id), made).await?;
    Ok(())
}

pub(super) async fn change_photos(
    phone: &Phone,
    user: &User,
    order: &Reference,
    change: NewPhotoChange,
    made: &Made,
) -> laravel::Result<()> {
    references::unused_key(phone, &change.submit_key).await?;
    let order = references::order(phone, order).await?;
    photo_changes::change(user, &order, change, Some(phone.id), made).await?;
    Ok(())
}
