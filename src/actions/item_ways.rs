//! Where an item can be bought, and whether one is the most of it (024 US1, US3). A row is never
//! edited, so that a sale made offline is checked against how the item was sold then.

use laravel::model::create;
use laravel::str::Uuid;
use serde_json::json;

use super::Made;
use super::add_on_sets::refused;
use crate::models::package_part::listed;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, HeldReason, ItemKind, ItemWay, ItemWays,
    NewAuditEntry, SoldAs, Way,
};
use crate::services::offers::Offers;
use crate::services::sales_ledger;

/// What the owner sent; `None` starts as the kind does, or keeps the stored value.
#[derive(Clone, Copy, Debug, Default)]
pub struct WayChanges {
    pub sold: Option<SoldAs>,
    pub one_only: Option<bool>,
}

/// Stores how `item` is sold from now on, unless it is sold so already. Runs in the transaction
/// that saves the item.
pub(super) async fn save(
    actor: Uuid,
    item: &CatalogueItem,
    changes: WayChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    let sent = changes.sold.map(|_| "sold");
    let Some(field) = sent.or(changes.one_only.map(|_| "one_only")) else {
        return Ok(());
    };
    if !Way::settable(item.kind) {
        return Err(refused(field, "Only a product or a service has this."));
    }
    let ways = ItemWays::of([item.id]).await?;
    let now = ways.now(item);
    let sold = changes.sold.unwrap_or(now.sold);
    let next = Way {
        sold,
        one_only: sold != SoldAs::NotSold && changes.one_only.unwrap_or(now.one_only),
    };
    if next == now {
        return Ok(());
    }
    if next.sold != now.sold {
        check(item, next.sold).await?;
    }
    // Two changes in one millisecond are two rows.
    let before = ways.latest(item.id);
    let from_ms = before.map_or(now_ms, |way| now_ms.max(way.from_ms + 1));
    let way = create!(ItemWay {
        shop_id: item.shop_id,
        item_id: item.id,
        from_ms,
        sold: next.sold,
        one_only: next.one_only,
        set_by: actor,
    })
    .await?;
    let mut data = sales_ledger::way_data(&way);
    if next.sold != now.sold {
        data["sold"] = json!({ "from": now.sold, "to": next.sold });
    }
    if next.one_only != now.one_only {
        data["one_only"] = json!({ "from": now.one_only, "to": next.one_only });
    }
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Item,
        entity_id: item.id,
        action: AuditAction::Update,
        data,
    })
    .await?;
    Ok(())
}

/// Whether how `item` is sold now, or was at some time before a sale that waited, is right for the sale.
pub(super) async fn fits(
    item: &CatalogueItem,
    right: impl Fn(Way) -> bool,
    made: &Made,
) -> laravel::Result<bool> {
    let ways = ItemWays::of([item.id]).await?;
    Ok(right_in(&ways, item, right, made))
}

/// The same, with the `ways` of the item already read.
pub(super) fn right_in(
    ways: &ItemWays,
    item: &CatalogueItem,
    right: impl Fn(Way) -> bool,
    made: &Made,
) -> bool {
    if made.waited() {
        made.accepted_despite(HeldReason::UnknownParts)
            || ways.until(item, made.ms).into_iter().any(right)
    } else {
        right(ways.now(item))
    }
}

/// Whether `item` is Not sold (027); of a sale that waited, whether it never was sold before.
pub(super) async fn not_sold(item: &CatalogueItem, made: &Made) -> laravel::Result<bool> {
    let ways = ItemWays::of([item.id]).await?;
    Ok(if made.waited() {
        !ways.until(item, made.ms).into_iter().any(Way::is_sold)
    } else {
        !ways.now(item).is_sold()
    })
}

/// Refuses what would leave an item on sale with a pick or an add-on that cannot be taken.
async fn check(item: &CatalogueItem, sold: SoldAs) -> laravel::Result<()> {
    let names = |of: Vec<&CatalogueItem>| -> Vec<String> {
        of.into_iter().map(|item| item.name.clone()).collect()
    };
    let offers = Offers::of(item.shop_id).await?;
    let (names, say): (_, fn(&str, bool) -> String) = match sold {
        SoldAs::Alone => return Ok(()),
        SoldAs::AddOn => (names(offers.picking(item.id)), |names, many| {
            let them = if many { "them" } else { "it" };
            format!("It is a pick in {names}. Take it out of {them} first.")
        }),
        SoldAs::Choice => (names(offers.offering(item.id)), |names, many| {
            let offer = if many { "offer" } else { "offers" };
            format!("{names} {offer} it as an add-on. Take it off there first.")
        }),
        SoldAs::NotSold if item.kind != ItemKind::Product => {
            return Err(refused("sold", "Only a product can be Not sold."));
        }
        SoldAs::NotSold => (offers.holding(item.id), |names, _| {
            format!("Take it out of {names} first.")
        }),
    };
    if names.is_empty() {
        return Ok(());
    }
    let words: Vec<&str> = names.iter().map(String::as_str).collect();
    Err(refused(
        "sold",
        say(&listed(&words, "and"), names.len() > 1),
    ))
}
