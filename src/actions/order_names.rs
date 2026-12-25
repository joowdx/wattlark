//! The customer's name of a sale and its order (014 research R9, 021 R10). It is kept only where it can be deleted; the
//! history says that one was set, never which.

use laravel::model::{create, update};
use laravel::str::Uuid;

use super::queue_entries::{self, Details, Submission};
use super::{Made, Refusal};
use crate::models::{Order, QueueEntry, QueueStep, SaleName, User};
use crate::services::queue_news;
use crate::support::transaction;

const LONGEST: usize = 40;

/// `name` as it is kept; None when nothing was typed.
pub fn checked(name: Option<String>) -> laravel::Result<Option<String>> {
    let Some(name) = name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()) else {
        return Ok(None);
    };
    if name.chars().count() > LONGEST {
        let message = format!("Use {LONGEST} characters or fewer.");
        return Err(Refusal::invalid("name", message));
    }
    Ok(Some(name))
}

/// Gives `sale` the name set at `ts_ms`, unless one made later is there already.
pub(super) async fn keep(shop: Uuid, sale: Uuid, name: &str, ts_ms: i64) -> laravel::Result<()> {
    let Some(mut known) = SaleName::find(sale).await? else {
        create!(SaleName {
            sale_id: sale,
            shop_id: shop,
            name: name.to_owned(),
            ts_ms,
        })
        .await?;
        return Ok(());
    };
    if known.ts_ms <= ts_ms {
        update!(known {
            name: name.to_owned(),
            ts_ms,
        })
        .await?;
    }
    Ok(())
}

/// Sets the name of `order`, or takes it away. The history says that it changed, never to what.
pub async fn change(
    actor: &User,
    order: &Order,
    submit_key: &str,
    name: Option<String>,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<()> {
    let name = checked(name)?;
    transaction::write(async || {
        if QueueEntry::known(order.shop_id, submit_key).await? {
            return Ok(());
        }
        // The name set last stays, whichever came first (research R9).
        if !changed_after(order.id, made.ms).await? {
            match &name {
                Some(name) => keep(order.shop_id, order.sale_id, name, made.ms).await?,
                None => forget(order.sale_id).await?,
            }
        }
        let by = Submission {
            user: actor.id,
            key: submit_key,
            phone,
            made,
        };
        queue_entries::store(order, QueueStep::Named, Details::default(), &by, 1).await?;
        queue_news::after_save(order).await
    })
    .await
}

async fn changed_after(order: Uuid, ts_ms: i64) -> laravel::Result<bool> {
    QueueEntry::query()
        .filter(QueueEntry::order_id.eq(order))
        .filter(QueueEntry::step.eq(QueueStep::Named))
        .filter(QueueEntry::ts_ms.gt(ts_ms))
        .exists()
        .await
}

async fn forget(sale: Uuid) -> laravel::Result<()> {
    SaleName::query()
        .filter(SaleName::sale_id.eq(sale))
        .delete()
        .await?;
    Ok(())
}
