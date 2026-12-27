//! What a package leaves out of what its parts use (027 US4): a new set when it changes. A set is
//! never edited, so that a sale takes what the package left out then.

use std::collections::HashMap;

use laravel::model::create;
use laravel::str::Uuid;
use serde_json::{Value, json};

use super::add_on_sets::refused;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemKind, LeftOut, LeftOutItem,
    LeftOutSet, NewAuditEntry, Out, PartSet, Uses,
};
use crate::services::sales_ledger;

/// Stores `sent` as what `package` leaves out from now on, unless it does already. What a part does
/// not use is not stored. Runs in the transaction that saves the package, after its parts.
pub(super) async fn save(
    actor: Uuid,
    package: &CatalogueItem,
    sent: &[Out],
    now_ms: i64,
) -> laravel::Result<()> {
    if package.kind != ItemKind::Package {
        let message = "Only a package leaves something out.";
        return if sent.is_empty() {
            Ok(())
        } else {
            Err(refused("left_out", message))
        };
    }
    let before = LeftOut::present([package.id]).await?.remove(&package.id);
    let stored = before.as_ref().map_or(&[][..], |before| &before.items);
    let next = kept(package, sent, stored).await?;
    if next == stored {
        return Ok(());
    }
    // Two changes in one millisecond are two sets.
    let from_ms = before
        .as_ref()
        .map_or(now_ms, |before| now_ms.max(before.set.from_ms + 1));
    let next = add(actor, package, next, from_ms).await?;
    tell(actor, package, stored, &next).await
}

/// Those of `sent` that a part uses, in the order of the model, and those of `stored` whose product
/// is retired: the form does not show them, and they count again when it is put back.
async fn kept(package: &CatalogueItem, sent: &[Out], stored: &[Out]) -> laravel::Result<Vec<Out>> {
    let parts = PartSet::present([package.id]).await?.remove(&package.id);
    let parts = parts.iter().flat_map(PartSet::item_ids);
    let uses = Uses::present(parts).await?;
    let used = |out: &&Out, paused: bool| {
        let uses = uses.get(&out.part);
        let mut items = uses.iter().flat_map(|uses| &uses.items);
        items.any(|used| used.product == out.product && used.paused == paused)
    };
    let sent = sent.iter().filter(|out| used(out, false));
    let paused = stored.iter().filter(|out| used(out, true));
    let mut kept: Vec<Out> = sent.chain(paused).copied().collect();
    kept.sort();
    kept.dedup();
    Ok(kept)
}

async fn add(
    actor: Uuid,
    package: &CatalogueItem,
    items: Vec<Out>,
    from_ms: i64,
) -> laravel::Result<LeftOut> {
    let set = create!(LeftOutSet {
        shop_id: package.shop_id,
        package_id: package.id,
        from_ms,
        set_by: actor,
    })
    .await?;
    for out in &items {
        create!(LeftOutItem {
            set_id: set.id,
            item_id: out.part,
            product_id: out.product,
            shop_id: package.shop_id,
        })
        .await?;
    }
    Ok(LeftOut { set, items })
}

/// The change in the history: the new set, and the names of what is left out and was before.
async fn tell(
    actor: Uuid,
    package: &CatalogueItem,
    before: &[Out],
    next: &LeftOut,
) -> laravel::Result<()> {
    let ids = before.iter().chain(&next.items);
    let named = CatalogueItem::query()
        .filter(CatalogueItem::id.is_in(ids.flat_map(|out| [out.part, out.product])));
    let named = named.get().await?.into_iter().map(|i| (i.id, i.name));
    let names: HashMap<Uuid, String> = named.collect();
    let told = |items: &[Out]| -> Value {
        let one =
            |out: &Out| json!({ "part": names.get(&out.part), "product": names.get(&out.product) });
        items.iter().map(one).collect()
    };
    let mut data = sales_ledger::left_out_set_data(next);
    data["left_out"] = json!({
        "package": package.name,
        "from": told(before),
        "to": told(&next.items),
    });
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(package.shop_id),
        entity: AuditEntity::Item,
        entity_id: package.id,
        action: AuditAction::Update,
        data,
    })
    .await?;
    Ok(())
}
