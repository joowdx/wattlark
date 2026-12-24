//! The customer's name of an order (014 research R9). It is kept only where it can be deleted; the
//! history says that one was set, never which.

use laravel::model::{create, update};

use super::Refusal;
use crate::models::{Order, OrderName};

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

/// Gives `order` the name set at `ts_ms`, unless one made later is there already.
pub(super) async fn keep(order: &Order, name: &str, ts_ms: i64) -> laravel::Result<()> {
    let Some(mut known) = OrderName::find(order.id).await? else {
        create!(OrderName {
            order_id: order.id,
            shop_id: order.shop_id,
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
