//! The price list of a shop (003 AS2-5 to AS2-7): list, add, and change an item.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{catalogue_items, item_pictures};
use crate::http::requests::catalogue::{StoreItem, UpdateItem};
use crate::http::resources::{CatalogueRow, PictureChoices};
use crate::models::{CatalogueItem, ItemKind, Shop, StockEntry, User};
use crate::services::Clock;

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let on_hand = StockEntry::on_hand_all(shop.id).await?;
    let mut items = Vec::new();
    for item in CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(shop.id))
        .order_by(CatalogueItem::name)
        .get()
        .await?
    {
        if let Some(price) = item.current_price().await? {
            let units = on_hand.get(&item.id).copied();
            items.push(CatalogueRow::new(item, price, units, &shop.currency));
        }
    }
    Ok(inertia::render(
        "Catalogue",
        props! {
            items,
            kinds => [ItemKind::Washer, ItemKind::Dryer, ItemKind::Product, ItemKind::Service],
            pictures => PictureChoices::all(),
            suggested_colour => item_pictures::suggested_colour(shop.id).await?,
        },
    ))
}

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreItem>,
) -> laravel::Result<Redirect> {
    let item = catalogue_items::create(owner.id, shop.id, input.into(), clock.wall_ms()).await?;
    inertia::flash("success", format!("{} added.", item.name))?;
    Ok(redirect!(index, shop.id))
}

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    catalogue_item: CatalogueItem,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateItem>,
) -> laravel::Result<Redirect> {
    let changes = input.changes();
    catalogue_items::update(owner.id, &catalogue_item, changes, clock.wall_ms()).await?;
    inertia::flash("success", format!("{} saved.", catalogue_item.name))?;
    Ok(redirect!(index, catalogue_item.shop_id))
}
