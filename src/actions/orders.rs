//! The order that the sale of a wash or a dry makes (014 US1), in the same save as the sale.

use laravel::model::create;

use super::sales::NewSale;
use super::{Made, Refusal, order_names, order_numbers};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Order, QueueEntry, QueueStep, Sale,
    SaleLine,
};
use crate::services::queue_ledger;

/// Makes the order of `sale`; a sale of only products and services has none.
pub(super) async fn make(
    sale: &Sale,
    lines: &[SaleLine],
    new: &NewSale,
    made: &Made,
) -> laravel::Result<()> {
    if !lines.iter().any(|l| l.item_kind.machine().is_some()) {
        return refuse_extras(new);
    }
    let name = order_names::checked(new.name.clone())?;
    let number = order_numbers::for_sale(sale, new.order_number).await?;
    let order = create!(Order {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        number_id: number.id,
        number: number.number,
    })
    .await?;
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(sale.recorded_by)),
        shop: Some(sale.shop_id),
        entity: AuditEntity::Order,
        entity_id: order.id,
        action: AuditAction::Create,
        data: queue_ledger::order_data(&order, lines),
    })
    .await?;
    if let Some(name) = name {
        order_names::keep(&order, &name, sale.ts_ms).await?;
        named(&order, sale, made).await?;
    }
    Ok(())
}

fn refuse_extras(new: &NewSale) -> laravel::Result<()> {
    let only = |what| format!("Only a wash or a dry has {what}.");
    if new.order_number.is_some() {
        return Err(Refusal::invalid("order_number", only("an order number")));
    }
    if new.name.is_some() {
        return Err(Refusal::invalid("name", only("a customer's name")));
    }
    Ok(())
}

/// That the sale came with a name, never which. The sale's id is its key: a sale is stored once.
async fn named(order: &Order, sale: &Sale, made: &Made) -> laravel::Result<()> {
    let entry = create!(QueueEntry {
        shop_id: order.shop_id,
        order_id: order.id,
        step: QueueStep::Named,
        user_id: sale.recorded_by,
        ts_ms: sale.ts_ms,
        arrived_ms: sale.arrived_ms,
        time_certain: sale.time_certain,
        phone_id: sale.phone_id,
        submit_key: sale.id.to_string(),
        position: 1,
    })
    .await?;
    AuditEntry::append(NewAuditEntry {
        actor: Some(made.actor(sale.recorded_by)),
        shop: Some(order.shop_id),
        entity: AuditEntity::QueueEntry,
        entity_id: entry.id,
        action: AuditAction::Record,
        data: queue_ledger::entry_data(&entry),
    })
    .await?;
    Ok(())
}
