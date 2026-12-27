//! Changes one item of the price list, also a variant of one (025). The caller has the transaction
//! open.

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::{ItemChanges, add_price, audit, pricing};
use crate::actions::{
    Refusal, add_on_sets, item_asks, item_packs, item_pictures, item_queues, item_uses, item_ways,
    left_out, package_parts,
};
use crate::models::{AuditAction, CatalogueItem};
use crate::services::sales_ledger;

/// What `item` can never be changed to.
pub(in crate::actions) fn check(
    item: &CatalogueItem,
    changes: &ItemChanges,
) -> laravel::Result<()> {
    if changes.kind.is_some_and(|k| k != item.kind) {
        return Err(Refusal::conflict(
            "kind_fixed",
            "kind",
            "an item keeps its kind; retire it and add a new item instead",
        ));
    }
    let unit = changes
        .unit
        .as_deref()
        .is_some_and(|u| !u.trim().is_empty());
    if !item.kind.stocked() && (unit || changes.low_stock.flatten().is_some()) {
        return Err(Refusal::invalid(
            "kind",
            "only a product has a unit and stock",
        ));
    }
    item_pictures::check(item.kind, changes.icon.as_deref(), changes.colour)?;
    changes.asked.on(item.asked_for(), item.kind)?;
    Ok(())
}

pub(in crate::actions) async fn change(
    actor: Uuid,
    item: &CatalogueItem,
    changes: &ItemChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    let ItemChanges {
        active,
        low_stock,
        colour,
        ..
    } = *changes;
    item_queues::check(item.shop_id, changes.asked).await?;
    let mut asked = changes.asked.on(item.asked_for(), item.kind)?;
    if active == Some(true) && !item.active {
        asked = item_queues::put_back(item, asked).await?;
    }
    let name = changes.name.as_deref().map(str::trim);
    let unit = changes.unit.as_deref().map(str::trim);
    let unit = unit.filter(|unit| !unit.is_empty());
    let icon = changes.icon.as_deref();
    let pack = match &changes.pack {
        Some(sent) => item_packs::checked(item.kind, sent.as_ref())?,
        None => item.pack(),
    };

    let mut changed = Map::new();
    if let Some(n) = name.filter(|n| *n != item.name) {
        changed.insert("name".into(), json!(n));
    }
    if let Some(a) = active.filter(|a| *a != item.active) {
        changed.insert("active".into(), json!(a));
        if item.family_id.is_some() {
            changed.insert("variant".into(), json!(name.unwrap_or(&item.name)));
        }
    }
    if let Some(u) = unit.filter(|u| Some(*u) != item.unit.as_deref()) {
        changed.insert("unit".into(), json!(u));
    }
    if let Some(l) = low_stock.filter(|l| *l != item.low_stock) {
        changed.insert("low_stock".into(), json!(l));
    }
    if let Some(i) = icon.filter(|i| Some(*i) != item.icon.as_deref()) {
        changed.insert("icon".into(), json!({ "from": item.icon, "to": i }));
    }
    if let Some(c) = colour.filter(|c| Some(*c) != item.colour) {
        changed.insert("colour".into(), json!({ "from": item.colour, "to": c }));
    }
    if let Some(told) = item_packs::told(item, pack.as_ref(), unit) {
        changed.insert("pack".into(), told);
    }
    item_asks::tell_changes(item, asked, &mut changed);
    item_queues::tell_change(item, asked, &mut changed).await?;
    if !changed.is_empty() {
        let (pack_name, pack_units) = pack.map(|pack| (pack.name, pack.units)).unzip();
        update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
            name: name.unwrap_or(&item.name).to_owned(),
            active: active.unwrap_or(item.active),
            unit: unit.or(item.unit.as_deref()).map(str::to_owned),
            low_stock: low_stock.unwrap_or(item.low_stock),
            pack_name,
            pack_units,
            icon: icon.or(item.icon.as_deref()).map(str::to_owned),
            colour: colour.or(item.colour),
            asks_photo: asked.photo,
            asks_name: asked.name,
            tracked: asked.tracked,
            queue_id: asked.queue,
        })
        .await?;
        audit(actor, item, AuditAction::Update, Value::Object(changed)).await?;
        let now = CatalogueItem::find_or_fail(item.id).await?;
        item_queues::after_save(&now, item.queue_now()).await?;
    }
    let previous = item.current_price().await?.map(|p| p.price_minor);
    let price = pricing::of_changes(item, changes, previous).await?;
    if let Some(price) = price.filter(|p| Some(p.0) != previous) {
        let row = add_price(actor, item, price, now_ms).await?;
        let mut data = sales_ledger::price_data(&row);
        data["previous_minor"] = json!(previous);
        audit(actor, item, AuditAction::SetPrice, data).await?;
    }
    if let Some(parts) = &changes.parts {
        package_parts::save(actor, item, parts, now_ms).await?;
    }
    item_ways::save(actor, item, changes.way, now_ms).await?;
    if let Some(add_ons) = &changes.add_ons {
        add_on_sets::save(actor, item, add_ons, now_ms).await?;
    }
    if let Some(uses) = &changes.uses {
        item_uses::set(actor, item, uses, now_ms).await?;
    }
    if let Some(sent) = &changes.left_out {
        left_out::save(actor, item, sent, now_ms).await?;
    }
    if let Some(active) = active.filter(|a| *a != item.active) {
        package_parts::check_active(item, active).await?;
        item_uses::pause(actor, item, !active, now_ms).await?;
    }
    Ok(())
}
