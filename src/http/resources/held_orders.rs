//! What a held record about an order says (014): the steps marked on it, the money taken for it, or
//! a request to take that money back.

use std::collections::HashMap;

use laravel::http::StatusCode;
use laravel::str::Uuid;
use serde::Serialize;

use super::SalePaymentResource;
use super::held_contents::{HeldContent, Read, SaleRef};
use super::held_records::money;
use super::sale_payments::Details;
use crate::actions::Made;
use crate::actions::later_payments::NewLaterPayment;
use crate::actions::phone_records::{Marks, NewMarks, Reference, order_named};
use crate::actions::photo_changes::{self, NewPhotoChange};
use crate::actions::queue_steps::NewStep;
use crate::actions::sale_payments;
use crate::actions::sale_photos::single_name;
use crate::models::{
    HeldName, HeldReason, LaterPayment, Machine, Order, Phone, PhoneRecord, PhotoChange, QueueStep,
    SaleName, Shop,
};
use crate::services::order_replay::Run;
use crate::services::order_states;

/// The order that a record names, by what is on its bag.
#[derive(Debug, Serialize)]
pub struct HeldOrder {
    pub id: Uuid,
    pub number: i64,
    pub name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HeldStep {
    pub step: QueueStep,
    pub run: Option<Run>,
    pub machine: Option<String>,
    pub reason: Option<String>,
}

pub(super) async fn read_marks(
    shop: &Shop,
    record: &PhoneRecord,
    new: NewMarks,
) -> laravel::Result<HeldContent> {
    let machines = Machine::query().filter(Machine::shop_id.eq(shop.id));
    let machines = machines.get().await?.into_iter();
    let machines: HashMap<Uuid, String> = machines.map(|m| (m.id, m.name)).collect();
    let plain = |step| HeldStep {
        step,
        run: None,
        machine: None,
        reason: None,
    };
    let steps = match new.marks {
        Marks::Steps(steps) => steps.iter().map(|s| HeldStep::new(s, &machines)).collect(),
        Marks::Undo { reason, .. } => vec![HeldStep {
            reason,
            ..plain(QueueStep::Undo)
        }],
        Marks::Named(_) => vec![plain(QueueStep::Named)],
    };
    Ok(HeldContent::Queue {
        order: order(record, &new.order).await?,
        // One that names the order keeps the name with it until the owner decides.
        name: HeldName::find(record.id).await?.map(|held| held.name),
        steps,
    })
}

pub(super) async fn read_payment(
    shop: &Shop,
    record: &PhoneRecord,
    named: &Reference,
    new: NewLaterPayment,
) -> laravel::Result<Read> {
    let amount_minor = new.shown_minor.unwrap_or_default();
    let stored = LaterPayment::recorded_on(record.phone_id, &record.record_key).await?;
    let details = Details::of_payments(stored.iter()).await?;
    let known = SalePaymentResource::by_receipt(details, &shop.currency).await?;
    let payment = match known.into_values().next() {
        Some(payment) => payment,
        None => SalePaymentResource::held(shop, record, new.payment, amount_minor).await?,
    };
    let clash = match &payment.reference {
        Some(number) if record.held_reason == Some(HeldReason::ReferenceUsed) => {
            sale_payments::live_with_reference(shop.id, number).await?
        }
        _ => None,
    };
    Ok(Read {
        content: Some(HeldContent::Payment {
            payment,
            payment_id: stored.map(|p| p.id),
            order: order(record, named).await?,
            amount: money(amount_minor, shop),
        }),
        clash: clash.map(|s| SaleRef::new(&s, shop)).transpose()?,
        ..Read::default()
    })
}

pub(super) async fn read_undo(
    shop: &Shop,
    record: &PhoneRecord,
    named: &Reference,
    reason: String,
) -> laravel::Result<HeldContent> {
    let payment = match named {
        Reference::Id(id) => LaterPayment::find(*id).await?,
        Reference::Key(key) => LaterPayment::recorded_on(record.phone_id, key).await?,
    };
    let payment = payment.filter(|p| p.shop_id == shop.id);
    let order = match &payment {
        Some(payment) => Order::with_sale(payment.sale_id).await?,
        None => None,
    };
    let amount = match &payment {
        Some(payment) => Some(money(payment.whole_minor().await?, shop)),
        None => None,
    };
    Ok(HeldContent::PaymentUndo {
        reason,
        order: known(order).await?,
        amount,
    })
}

pub(super) async fn read_photos(
    record: &PhoneRecord,
    named: &Reference,
    new: &NewPhotoChange,
) -> laravel::Result<HeldContent> {
    let order = find(record, named).await?;
    let (mut item, mut why, mut undo_first) = (None, None, false);
    if let Some(order) = &order {
        let state = order_states::of(vec![order.clone()]).await?.pop();
        let bought = state.as_ref().map_or(&[][..], |state| &state.bought);
        let named = bought.iter().find(|item| new.is_of(item));
        item = named.map(|item| single_name(bought, item, new.piece));
        let now = photo_changes::refused_for(order, new, &Made::now()).await?;
        let then = photo_changes::refused_for(order, new, &Made::of(record, None)).await?;
        let voided = state.is_some_and(|state| state.voided_ms.is_some());
        undo_first = now == Some(photo_changes::LOCKED) && !voided;
        why = match then.or(now) {
            Some(_) if voided => Some("sale_voided"),
            why => why,
        };
    }
    Ok(HeldContent::Photos {
        order: known(order).await?,
        change: new.change().unwrap_or(PhotoChange::Added),
        item,
        why,
        undo_first,
    })
}

async fn order(record: &PhoneRecord, named: &Reference) -> laravel::Result<Option<HeldOrder>> {
    known(find(record, named).await?).await
}

/// None while the sale that makes it is held, or when it is unknown.
pub(super) async fn find(
    record: &PhoneRecord,
    named: &Reference,
) -> laravel::Result<Option<Order>> {
    let phone = Phone::find_or_fail(record.phone_id).await?;
    match order_named(&phone, named).await {
        Ok(order) => Ok(Some(order)),
        Err(error) if error.status() == StatusCode::NOT_FOUND => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) async fn known(order: Option<Order>) -> laravel::Result<Option<HeldOrder>> {
    let Some(order) = order else {
        return Ok(None);
    };
    let name = SaleName::of([order.sale_id]).await?;
    Ok(Some(HeldOrder {
        id: order.id,
        number: order.number,
        name: name.into_values().next(),
    }))
}

impl HeldStep {
    fn new(step: &NewStep, machines: &HashMap<Uuid, String>) -> Self {
        let machine = |id: &Uuid| machines.get(id).cloned();
        let (step, run, machine, reason) = match step {
            NewStep::PutIn(into) => (
                QueueStep::PutIn,
                Some(into.run),
                machine(&into.machine),
                None,
            ),
            NewStep::Move(into) => (
                QueueStep::Move,
                Some(into.run),
                machine(&into.machine),
                None,
            ),
            NewStep::TakeOut(run) => (QueueStep::TakeOut, Some(*run), None, None),
            NewStep::StillIn(run) => (QueueStep::StillIn, Some(*run), None, None),
            NewStep::NotDone { run, reason } => {
                (QueueStep::NotDone, Some(*run), None, Some(reason.clone()))
            }
            NewStep::Packed => (QueueStep::Packed, None, None, None),
            NewStep::Started(_) => (QueueStep::Started, None, None, None),
            NewStep::Finished(_) => (QueueStep::Finished, None, None, None),
            NewStep::Released { reason, .. } => (QueueStep::Released, None, None, reason.clone()),
            NewStep::Undo { reason, .. } => (QueueStep::Undo, None, None, reason.clone()),
        };
        Self {
            step,
            run,
            machine,
            reason,
        }
    }
}
