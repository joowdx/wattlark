//! The price list (003 US2, 010 US2): add an item with its kind and first price, and for a product
//! its unit and opening stock, and for a product or service its picture (016); rename, retire or
//! reactivate it, and change its price, low-stock level or picture. A price is never edited; a
//! change appends one (003 research R8). The kind never changes. One that was never sold can be
//! deleted (030).

pub(super) mod adding;
pub(super) mod changing;
pub mod deleting;
mod pricing;

use laravel::model::create;
use laravel::str::Uuid;
use serde_json::Value;

use super::item_asks::AskedChanges;
use super::item_packs::WantedPack;
use super::item_uses::WantedUse;
use super::item_variants::CHANGED;
use super::item_ways::WayChanges;
use super::package_parts::NewPart;
use super::{Refusal, item_variants};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemFamily, ItemKind, ItemPrice,
    NewAuditEntry, Out,
};
use crate::support::{Money, transaction};

pub struct NewItem {
    pub name: String,
    pub kind: ItemKind,
    /// None only for a product that is Not sold (027).
    pub price: Option<Money>,
    /// Products only: what one unit is ("sachet"), the units on the shelf, the low-stock level.
    pub unit: Option<String>,
    pub opening: Option<i64>,
    pub low_stock: Option<i64>,
    /// What it comes in (027).
    pub pack: Option<WantedPack>,
    /// The picture of a product or service; None takes the one the form suggests (016 AS2-5).
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub asked: AskedChanges,
    pub way: WayChanges,
    /// Its add-ons in order (024); None for none.
    pub add_ons: Option<Vec<Uuid>>,
    /// What it uses each time it is sold (027); None for nothing.
    pub uses: Option<Vec<WantedUse>>,
    /// What is in a package, None for another kind.
    pub parts: Option<Vec<NewPart>>,
    /// What it leaves out of what its parts use (027).
    pub left_out: Option<Vec<Out>>,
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
    pub pack: Option<Option<WantedPack>>,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub asked: AskedChanges,
    pub way: WayChanges,
    pub add_ons: Option<Vec<Uuid>>,
    pub uses: Option<Vec<WantedUse>>,
    pub parts: Option<Vec<NewPart>>,
    pub left_out: Option<Vec<Out>>,
}

pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: NewItem,
    now_ms: i64,
) -> laravel::Result<CatalogueItem> {
    adding::check(&new)?;
    transaction::write(async || {
        refuse_taken_name(shop, &new.name, None).await?;
        adding::add(actor, shop, &new, None, now_ms).await
    })
    .await
}

pub async fn update(
    actor: Uuid,
    item: &CatalogueItem,
    changes: ItemChanges,
    now_ms: i64,
) -> laravel::Result<()> {
    let item = &still_listed(item).await?;
    changing::check(item, &changes)?;
    if item.family_id.is_some() {
        return item_variants::retire::change_one(actor, item, &changes, now_ms).await;
    }
    transaction::write(async || {
        if let Some(name) = &changes.name {
            refuse_taken_name(item.shop_id, name, Some(item.id)).await?;
        }
        changing::change(actor, item, &changes, now_ms).await
    })
    .await
}

/// `item` as it is now. A page that was opened before may still show a row that went since (025).
pub(super) async fn still_listed(item: &CatalogueItem) -> laravel::Result<CatalogueItem> {
    let now = CatalogueItem::query()
        .filter(CatalogueItem::listed(item.shop_id))
        .filter(CatalogueItem::id.eq(item.id));
    now.first()
        .await?
        .ok_or_else(|| super::add_on_sets::refused("name", CHANGED))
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

/// An item with variants has a name too, though none of its variants is named so.
pub(super) async fn refuse_taken_name(
    shop: Uuid,
    name: &str,
    except: Option<Uuid>,
) -> laravel::Result<()> {
    let name = name.trim().to_owned();
    let item = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop))
        .filter(CatalogueItem::name.eq(name.clone()));
    let item = item.first().await?;
    let family = ItemFamily::query()
        .filter(ItemFamily::shop_id.eq(shop))
        .filter(ItemFamily::ended_ms.is_null())
        .filter(ItemFamily::name.eq(name));
    if item.is_some_and(|other| Some(other.id) != except) || family.exists().await? {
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
