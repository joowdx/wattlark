//! One variant by itself: retired or put back, or at another price or low-stock level (025 AS4-5 to
//! AS4-8). What it shares with the others is changed on the item.

use laravel::model::update;
use laravel::str::Uuid;

use crate::actions::add_on_sets::refused;
use crate::actions::catalogue_items::{ItemChanges, changing};
use crate::models::CatalogueItem;
use crate::support::transaction;

pub(in crate::actions) async fn change_one(
    actor: Uuid,
    item: &CatalogueItem,
    changes: &ItemChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    if let Some(field) = shared(changes) {
        return Err(refused(
            field,
            "All variants have this alike. Change the item.",
        ));
    }
    transaction::write(async || {
        if let Some(active) = changes.active.filter(|active| *active != item.active) {
            let of_item = || {
                CatalogueItem::query()
                    .filter(CatalogueItem::listed(item.shop_id))
                    .filter(CatalogueItem::family_id.eq(item.family_id))
            };
            let on = of_item().filter(CatalogueItem::active.eq(true));
            let on = on.count().await?;
            if !active && on == 1 {
                return Err(refused(
                    "active",
                    "Leave at least one variant on. To stop selling all, retire the item.",
                ));
            }
            // With one of them back the item is on sale, so none waits to come back with it.
            update!(of_item() { retired_with_item: false }).await?;
        }
        changing::change(actor, item, changes, now_ms).await
    })
    .await
}

/// The first field sent that is the same for all variants.
fn shared(changes: &ItemChanges) -> Option<&'static str> {
    let ItemChanges { asked, way, .. } = changes;
    let sent = [
        ("name", changes.name.is_some()),
        ("unit", changes.unit.is_some()),
        ("pack", changes.pack.is_some()),
        ("icon", changes.icon.is_some()),
        ("colour", changes.colour.is_some()),
        ("asks_photo", asked.photo.is_some()),
        ("asks_name", asked.name.is_some()),
        ("tracked", asked.tracked.is_some()),
        ("queue_id", asked.queue.is_some()),
        ("sold", way.sold.is_some()),
        ("one_only", way.one_only.is_some()),
        ("add_ons", changes.add_ons.is_some()),
        ("uses", changes.uses.is_some()),
        ("parts", changes.parts.is_some()),
    ];
    let sent = sent.into_iter().find(|(_, sent)| *sent);
    sent.map(|(field, _)| field)
}
