//! The order that the sale of a wash, a dry or a tracked service makes (014 US1, 021 US4), in the same save as the sale.

use laravel::model::create;

use super::queue_entries::{self, Details, Submission};
use super::{Made, Refusal, order_numbers};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Order, QueueStep, Sale, SoldItem,
};
use crate::services::{queue_ledger, queue_news};

/// Makes the order of `sale`, with the `number` its tablet gave it, and says that the sale is `named`.
/// A sale with nothing to do has none.
pub(super) async fn make(
    sale: &Sale,
    sold: &[SoldItem],
    number: Option<i64>,
    named: bool,
    made: &Made,
) -> laravel::Result<()> {
    if !SoldItem::any_to_do(sold) {
        return refuse_number(number);
    }
    let number = order_numbers::for_sale(sale, number).await?;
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
        data: queue_ledger::order_data(&order, sold),
    })
    .await?;
    if named {
        tell_named(&order, sale, made).await?;
    }
    queue_news::after_save(&order).await
}

fn refuse_number(number: Option<i64>) -> laravel::Result<()> {
    let message = "Only a wash, a dry or a tracked service has an order number.";
    number.map_or(Ok(()), |_| Err(Refusal::invalid("order_number", message)))
}

/// That the sale came with a name, never which. The sale's id is its key: a sale is stored once.
async fn tell_named(order: &Order, sale: &Sale, made: &Made) -> laravel::Result<()> {
    let by = Submission {
        user: sale.recorded_by,
        key: &sale.id.to_string(),
        phone: sale.phone_id,
        made,
    };
    queue_entries::store(order, QueueStep::Named, Details::default(), &by, 1).await?;
    Ok(())
}
