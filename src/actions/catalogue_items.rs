//! The price list (003 US2): add an item with its first price, rename, retire or reactivate it,
//! and change its price. A price is never edited; a change appends one (research R8).

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::{Map, Value, json};

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemKind, ItemPrice, NewAuditEntry,
};
use crate::services::sales_ledger;
use crate::support::{Money, transaction};

pub struct NewItem {
    pub name: String,
    pub kind: ItemKind,
    pub price: Money,
}

/// What an owner changes on an item; `None` keeps the stored value.
#[derive(Default)]
pub struct ItemChanges {
    pub name: Option<String>,
    pub active: Option<bool>,
    pub price: Option<Money>,
}

pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: NewItem,
    now_ms: i64,
) -> laravel::Result<CatalogueItem> {
    transaction::write(async || {
        refuse_taken_name(shop, &new.name, None).await?;
        let item = create!(CatalogueItem {
            shop_id: shop,
            name: new.name.trim().to_owned(),
            kind: new.kind,
            created_ms: now_ms,
        })
        .await?;
        let price = add_price(actor, &item, new.price, now_ms).await?;
        let mut data = sales_ledger::price_data(&price);
        data["name"] = json!(item.name);
        data["kind"] = json!(item.kind);
        audit(actor, &item, AuditAction::Create, data).await?;
        Ok(item)
    })
    .await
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
    } = changes;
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
        if !changed.is_empty() {
            update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
                name: name.clone().unwrap_or_else(|| item.name.clone()),
                active: active.unwrap_or(item.active),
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
