//! Adds one item to the price list: a plain one, or a variant of an item (025). The caller has the
//! transaction open.

use laravel::model::create;
use laravel::str::Uuid;
use serde_json::json;

use super::{NewItem, add_price, audit, pricing};
use crate::actions::{
    Refusal, add_on_sets, item_asks, item_packs, item_pictures, item_queues, item_uses, item_ways,
    left_out, opening_stock, package_parts,
};
use crate::models::{AskedFor, AuditAction, CatalogueItem, ItemKind, VariantValue, item_picture};
use crate::services::sales_ledger;

/// The item that a new one is a variant of.
pub(in crate::actions) struct VariantOf {
    pub family: Uuid,
    /// The value it has of each option, and the names of those values.
    pub values: Vec<(Uuid, Uuid)>,
    pub names: Vec<String>,
}

/// What no item of this kind can be added with.
pub(in crate::actions) fn check(new: &NewItem) -> laravel::Result<()> {
    let product = new.kind.stocked();
    let unit = new.unit.as_deref().map(str::trim);
    if product && unit.is_none_or(str::is_empty) {
        return Err(Refusal::invalid(
            "unit",
            "say what one unit is, like sachet or bottle",
        ));
    }
    let unit = unit.filter(|unit| !unit.is_empty());
    if !product && (unit.is_some() || new.opening.is_some() || new.low_stock.is_some()) {
        return Err(Refusal::invalid(
            "kind",
            "only a product has a unit and stock",
        ));
    }
    item_pictures::check(new.kind, new.icon.as_deref(), new.colour)?;
    new.asked.on(AskedFor::start(new.kind), new.kind)?;
    pricing::of_new(new)?;
    Ok(())
}

pub(in crate::actions) async fn add(
    actor: Uuid,
    shop: Uuid,
    new: &NewItem,
    of: Option<&VariantOf>,
    now_ms: i64,
) -> laravel::Result<CatalogueItem> {
    let asked = new.asked.on(AskedFor::start(new.kind), new.kind)?;
    item_queues::check(shop, new.asked).await?;
    let unit = new.unit.as_deref().map(str::trim).filter(|u| !u.is_empty());
    let plain = item_picture::plain_icon(new.kind).map(str::to_owned);
    let colour = match new.colour {
        Some(chosen) => Some(chosen),
        None => item_pictures::starting_colour(shop, new.kind).await?,
    };
    let pack = item_packs::checked(new.kind, new.pack.as_ref())?;
    let (pack_name, pack_units) = pack.map(|pack| (pack.name, pack.units)).unzip();
    let item = create!(CatalogueItem {
        shop_id: shop,
        name: new.name.trim().to_owned(),
        kind: new.kind,
        unit: unit.map(str::to_owned),
        low_stock: new.low_stock,
        pack_name,
        pack_units,
        icon: new.icon.clone().or(plain),
        colour,
        asks_photo: asked.photo,
        asks_name: asked.name,
        tracked: asked.tracked,
        queue_id: asked.queue,
        created_ms: now_ms,
        family_id: of.map(|of| of.family),
    })
    .await?;
    if let Some(of) = of {
        give_values(&item, &of.values).await?;
    }
    let mut data = json!({});
    if let Some(price) = pricing::of_new(new)? {
        let price = add_price(actor, &item, price, now_ms).await?;
        data = sales_ledger::price_data(&price);
    }
    data["name"] = json!(item.name);
    data["kind"] = json!(item.kind);
    item_asks::tell(&item, &mut data);
    if item.kind.stocked() {
        data["unit"] = json!(item.unit);
        data["low_stock"] = json!(item.low_stock);
        if let Some(pack) = item.pack() {
            data["pack"] = json!(pack);
        }
    }
    if let (Some(icon), Some(colour)) = (&item.icon, item.colour) {
        data["icon"] = json!(icon);
        data["colour"] = json!(colour);
    }
    if let Some(of) = of {
        data["family"] = json!(of.family);
        data["values"] = json!(of.names);
    }
    audit(actor, &item, AuditAction::Create, data).await?;
    item_queues::after_save(&item, None).await?;
    if item.kind.stocked() {
        opening_stock::write(actor, &item, new.opening.unwrap_or(0), now_ms).await?;
    }
    if item.kind == ItemKind::Package || new.parts.is_some() {
        let parts = new.parts.as_deref().unwrap_or_default();
        package_parts::save(actor, &item, parts, now_ms).await?;
    }
    item_ways::save(actor, &item, new.way, now_ms).await?;
    if let Some(add_ons) = &new.add_ons {
        add_on_sets::save(actor, &item, add_ons, now_ms).await?;
    }
    if let Some(uses) = &new.uses {
        item_uses::set(actor, &item, uses, now_ms).await?;
    }
    if let Some(sent) = &new.left_out {
        left_out::save(actor, &item, sent, now_ms).await?;
    }
    Ok(item)
}

/// Stores which value `item` has of each option in `values`.
pub(in crate::actions) async fn give_values(
    item: &CatalogueItem,
    values: &[(Uuid, Uuid)],
) -> laravel::Result<()> {
    for (option, value) in values {
        create!(VariantValue {
            item_id: item.id,
            option_id: *option,
            shop_id: item.shop_id,
            value_id: *value,
        })
        .await?;
    }
    Ok(())
}
