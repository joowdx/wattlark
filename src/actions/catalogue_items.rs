//! The price list (003 US2, 010 US2): add an item with its kind and first price, and for a product
//! its unit and opening stock, and for a product or service its picture (016); rename, retire or
//! reactivate it, and change its price, low-stock level or picture. A price is never edited; a
//! change appends one (003 research R8). The kind never changes.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::item_asks::{self, AskedChanges};
use super::package_parts::{self, NewPart};
use super::{Refusal, item_pictures};
use crate::models::{
    AskedFor, AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemKind, ItemPrice,
    NewAuditEntry, StockEntry, StockType, item_picture,
};
use crate::services::{sales_ledger, stock_ledger};
use crate::support::{Money, transaction};

pub struct NewItem {
    pub name: String,
    pub kind: ItemKind,
    pub price: Money,
    /// Products only: what one unit is ("sachet"), the units on the shelf, the low-stock level.
    pub unit: Option<String>,
    pub opening: Option<i64>,
    pub low_stock: Option<i64>,
    /// The picture of a product or service; None takes the one the form suggests (016 AS2-5).
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub asked: AskedChanges,
    /// What is in a package, None for another kind.
    pub parts: Option<Vec<NewPart>>,
}

/// What an owner changes on an item; `None` keeps the stored value.
#[derive(Default)]
pub struct ItemChanges {
    pub name: Option<String>,
    pub active: Option<bool>,
    pub price: Option<Money>,
    /// Refused unless it is the item's kind already (AS2-3).
    pub kind: Option<ItemKind>,
    pub unit: Option<String>,
    /// `Some(None)` clears the level.
    pub low_stock: Option<Option<i64>>,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub asked: AskedChanges,
    pub parts: Option<Vec<NewPart>>,
}

pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: NewItem,
    now_ms: i64,
) -> laravel::Result<CatalogueItem> {
    let product = new.kind.stocked();
    let unit = new.unit.as_deref().map(str::trim).filter(|u| !u.is_empty());
    if product && unit.is_none() {
        return Err(Refusal::invalid(
            "unit",
            "say what one unit is, like sachet or bottle",
        ));
    }
    if !product && (unit.is_some() || new.opening.is_some() || new.low_stock.is_some()) {
        return Err(Refusal::invalid(
            "kind",
            "only a product has a unit and stock",
        ));
    }
    item_pictures::check(new.kind, new.icon.as_deref(), new.colour)?;
    let asked = new.asked.on(AskedFor::start(new.kind), new.kind)?;
    let unit = unit.map(str::to_owned);
    let plain = item_picture::plain_icon(new.kind).map(str::to_owned);
    let icon = new.icon.clone().or(plain);
    transaction::write(async || {
        refuse_taken_name(shop, &new.name, None).await?;
        let colour = match new.colour {
            Some(chosen) => Some(chosen),
            None => item_pictures::starting_colour(shop, new.kind).await?,
        };
        let item = create!(CatalogueItem {
            shop_id: shop,
            name: new.name.trim().to_owned(),
            kind: new.kind,
            unit: unit.clone(),
            low_stock: new.low_stock,
            icon: icon.clone(),
            colour,
            asks_photo: asked.photo,
            asks_name: asked.name,
            tracked: asked.tracked,
            created_ms: now_ms,
        })
        .await?;
        let price = add_price(actor, &item, new.price, now_ms).await?;
        let mut data = sales_ledger::price_data(&price);
        data["name"] = json!(item.name);
        data["kind"] = json!(item.kind);
        item_asks::tell(&item, &mut data);
        if product {
            data["unit"] = json!(item.unit);
            data["low_stock"] = json!(item.low_stock);
        }
        if let (Some(icon), Some(colour)) = (&item.icon, item.colour) {
            data["icon"] = json!(icon);
            data["colour"] = json!(colour);
        }
        audit(actor, &item, AuditAction::Create, data).await?;
        if product {
            open_stock(actor, &item, new.opening.unwrap_or(0), now_ms).await?;
        }
        if item.kind == ItemKind::Package || new.parts.is_some() {
            let parts = new.parts.as_deref().unwrap_or_default();
            package_parts::save(actor, &item, parts, now_ms).await?;
        }
        Ok(item)
    })
    .await
}

/// The product's first stock entry: the units on the shelf when it was added (AS2-2).
async fn open_stock(
    actor: Uuid,
    item: &CatalogueItem,
    units: i64,
    now_ms: i64,
) -> laravel::Result<()> {
    let entry = create!(StockEntry {
        shop_id: item.shop_id,
        item_id: item.id,
        r#type: StockType::Opening,
        delta: units,
        recorded_by: actor,
        ts_ms: now_ms,
        arrived_ms: now_ms,
        time_certain: true,
    })
    .await?;
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Stock,
        entity_id: entry.id,
        action: AuditAction::Opening,
        data: stock_ledger::stock_data(&entry),
    })
    .await?;
    Ok(())
}

pub async fn update(
    actor: Uuid,
    item: &CatalogueItem,
    changes: ItemChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    let ItemChanges {
        name,
        active,
        price,
        kind,
        unit,
        low_stock,
        icon,
        colour,
        asked,
        parts,
    } = changes;
    if kind.is_some_and(|k| k != item.kind) {
        return Err(Refusal::conflict(
            "kind_fixed",
            "kind",
            "an item keeps its kind; retire it and add a new item instead",
        ));
    }
    let unit = unit.map(|u| u.trim().to_owned()).filter(|u| !u.is_empty());
    if !item.kind.stocked() && (unit.is_some() || low_stock.flatten().is_some()) {
        return Err(Refusal::invalid(
            "kind",
            "only a product has a unit and stock",
        ));
    }
    item_pictures::check(item.kind, icon.as_deref(), colour)?;
    let asked = asked.on(item.asked_for(), item.kind)?;
    let name = name.map(|n| n.trim().to_owned());
    transaction::write(async || {
        if let Some(n) = &name {
            refuse_taken_name(item.shop_id, n, Some(item.id)).await?;
        }
        let mut changed = Map::new();
        if let Some(n) = name.as_ref().filter(|n| **n != item.name) {
            changed.insert("name".into(), json!(n));
        }
        if let Some(a) = active.filter(|a| *a != item.active) {
            changed.insert("active".into(), json!(a));
        }
        if let Some(u) = unit.as_ref().filter(|u| Some(*u) != item.unit.as_ref()) {
            changed.insert("unit".into(), json!(u));
        }
        if let Some(l) = low_stock.filter(|l| *l != item.low_stock) {
            changed.insert("low_stock".into(), json!(l));
        }
        if let Some(i) = icon.as_ref().filter(|i| Some(*i) != item.icon.as_ref()) {
            changed.insert("icon".into(), json!({ "from": item.icon, "to": i }));
        }
        if let Some(c) = colour.filter(|c| Some(*c) != item.colour) {
            changed.insert("colour".into(), json!({ "from": item.colour, "to": c }));
        }
        item_asks::tell_changes(item, asked, &mut changed);
        if !changed.is_empty() {
            update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
                name: name.clone().unwrap_or_else(|| item.name.clone()),
                active: active.unwrap_or(item.active),
                unit: unit.clone().or_else(|| item.unit.clone()),
                low_stock: low_stock.unwrap_or(item.low_stock),
                icon: icon.clone().or_else(|| item.icon.clone()),
                colour: colour.or(item.colour),
                asks_photo: asked.photo,
                asks_name: asked.name,
                tracked: asked.tracked,
            })
            .await?;
            audit(actor, item, AuditAction::Update, Value::Object(changed)).await?;
        }
        let previous = item.current_price().await?.map(|p| p.price_minor);
        if let Some(price) = price.filter(|p| Some(p.0) != previous) {
            let row = add_price(actor, item, price, now_ms).await?;
            let mut data = sales_ledger::price_data(&row);
            data["previous_minor"] = json!(previous);
            audit(actor, item, AuditAction::SetPrice, data).await?;
        }
        if let Some(parts) = &parts {
            package_parts::save(actor, item, parts, now_ms).await?;
        }
        if let Some(active) = active.filter(|a| *a != item.active) {
            package_parts::check_active(item, active).await?;
        }
        Ok(())
    })
    .await
}

async fn add_price(
    actor: Uuid,
    item: &CatalogueItem,
    price: Money,
    now_ms: i64,
) -> laravel::Result<ItemPrice> {
    create!(ItemPrice {
        shop_id: item.shop_id,
        item_id: item.id,
        price_minor: price.0,
        from_ms: now_ms,
        set_by: actor,
    })
    .await
}

async fn refuse_taken_name(shop: Uuid, name: &str, except: Option<Uuid>) -> laravel::Result<()> {
    let taken = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(shop))
        .filter(CatalogueItem::name.eq(name.trim().to_owned()))
        .first()
        .await?
        .is_some_and(|other| Some(other.id) != except);
    if taken {
        return Err(Refusal::conflict(
            "name_taken",
            "name",
            "this shop already sells an item with this name",
        ));
    }
    Ok(())
}

async fn audit(
    actor: Uuid,
    item: &CatalogueItem,
    action: AuditAction,
    data: Value,
) -> laravel::Result<()> {
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Item,
        entity_id: item.id,
        action,
        data,
    })
    .await?;
    Ok(())
}
