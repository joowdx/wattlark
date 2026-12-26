//! What a record does: the same action the web and the app have always used, at the time it was made.

use super::{Reference, Work, orders, references};
use crate::actions::places::Place;
use crate::actions::{
    Made, Refusal, order_additions, sales, shift_closings, shifts, stock, void_requests,
};
use crate::models::{EndReason, Phone, PhoneSession, SalePolicy, Shop, User};
use crate::support::on_heap;

pub(super) async fn apply(
    phone: &Phone,
    user: &User,
    work: Work,
    made: &Made,
    session: Option<&PhoneSession>,
) -> laravel::Result<()> {
    let from = Some(phone.id);
    match work {
        Work::ShiftOpen { float } => {
            on_heap(|| shifts::open(user, phone.shop_id, float, from, made)).await?;
        }
        Work::ShiftClose { shift, counted } => {
            if made.waited() {
                refuse_second_closing(phone, user, &shift).await?;
            }
            let shift = references::own_open_shift(phone, user, &shift).await?;
            on_heap(|| shift_closings::close(user, &shift, counted, from, made)).await?;
            end_sessions(phone, user, made, session).await?;
        }
        Work::Sale { shift, sale } => {
            references::unused_key(phone, &sale.submit_key).await?;
            let shift = references::shift_to_sell_in(phone, user, &shift, made).await?;
            on_heap(|| sales::record(user, Place::Shift(&shift), sale, from, made)).await?;
        }
        Work::Addition {
            shift,
            order,
            addition,
        } => {
            references::unused_key(phone, &addition.submit_key).await?;
            let shift = references::shift_to_sell_in(phone, user, &shift, made).await?;
            let order = references::order(phone, &order).await?;
            let place = Place::Shift(&shift);
            on_heap(|| order_additions::record(user, &order, place, addition, from, made)).await?;
        }
        Work::VoidRequest { sale, reason } => {
            let sale = references::sale(phone, &sale).await?;
            if session.is_some() && !SalePolicy::request_void(user, &sale).await?.allowed() {
                return Err(laravel::abort(404));
            }
            on_heap(|| void_requests::request(user, &sale, &reason, from, made)).await?;
        }
        Work::Stock(new) => {
            references::unused_key(phone, &new.submit_key).await?;
            let shop = Shop::find_or_fail(phone.shop_id).await?;
            on_heap(|| stock::record(user, &shop, new, from, made)).await?;
        }
        Work::Queue(new) => on_heap(|| orders::mark(phone, user, new, made)).await?,
        Work::Payment {
            order,
            shift,
            sales,
            payment,
        } => {
            let named = orders::PaidFor {
                order: &order,
                sales: &sales,
            };
            on_heap(|| orders::pay(phone, user, named, &shift, payment, made)).await?;
        }
        Work::PaymentUndo { payment, reason } => {
            on_heap(|| orders::undo_payment(phone, user, &payment, &reason, made)).await?;
        }
        Work::Photos { order, change } => {
            on_heap(|| orders::change_photos(phone, user, &order, change, made)).await?;
        }
    }
    Ok(())
}

/// An attendant who waits is told there is no open shift; the owner is told what happened to it.
async fn refuse_second_closing(
    phone: &Phone,
    user: &User,
    shift: &Reference,
) -> laravel::Result<()> {
    match references::own_shift(phone, user, shift).await? {
        Some(shift) if !shift.is_open() => Err(Refusal::conflict(
            "shift_already_closed",
            "_form",
            "This shift was already closed.",
        )),
        _ => Ok(()),
    }
}

/// Closing the shift is the attendant's last act on the tablet (010 AS1-7), also when it was closed
/// offline: a session from before the closing ends.
async fn end_sessions(
    phone: &Phone,
    user: &User,
    made: &Made,
    session: Option<&PhoneSession>,
) -> laravel::Result<()> {
    if let Some(session) = session {
        return PhoneSession::end(session.id, EndReason::ShiftClosed, made.arrived_ms).await;
    }
    let before = PhoneSession::query()
        .filter(PhoneSession::phone_id.eq(phone.id))
        .filter(PhoneSession::user_id.eq(user.id))
        .filter(PhoneSession::ended_ms.is_null())
        .filter(PhoneSession::started_ms.le(made.ms))
        .get()
        .await?;
    for session in before {
        PhoneSession::end(session.id, EndReason::ShiftClosed, made.arrived_ms).await?;
    }
    Ok(())
}
