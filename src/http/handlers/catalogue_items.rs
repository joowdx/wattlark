//! The price list of a shop (003 AS2-5 to AS2-7): list, add, change and
//! delete (030) an item.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::catalogue_items::{self, deleting};
use crate::actions::{item_pictures, item_variants};
use crate::http::requests::catalogue::{StoreItem, UpdateItem};
use crate::http::resources::families::sort_by_item;
use crate::http::resources::{
    CatalogueRow, FamilyResource, ItemUses, PartResource, PictureChoices, QueueChoice,
};
use crate::models::{CatalogueItem, Shop, StockEntry, User};
use crate::services::Clock;
use crate::services::item_usage::ItemUsage;
use crate::services::offers::Offers;

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let on_hand = StockEntry::on_hand_all(shop.id).await?;
    let mut items = Vec::new();
    let mut stored = CatalogueItem::query()
        .filter(CatalogueItem::listed(shop.id))
        .get()
        .await?;
    let offers = Offers::of(shop.id).await?;
    let usage = ItemUsage::of(shop.id).await?;
    sort_by_item(&mut stored, &offers.families, |item| item);
    // By kind, in the owner's order, and then as before (028 US6).
    let kinds = shop.kinds();
    stored.sort_by_key(|item| kinds.iter().position(|kind| *kind == item.kind));
    let uses = ItemUses::of(&stored, &offers.families).await?;
    let mut parts = PartResource::of_packages(stored.iter()).await?;
    for item in stored {
        let sold = offers.way(&item).is_sold();
        let price = item.current_price().await?.filter(|_| sold);
        if price.is_some() || !sold {
            let units = on_hand.get(&item.id).copied();
            let parts = parts.remove(&item.id);
            items.push(CatalogueRow::new(
                item,
                price,
                units,
                parts,
                (&offers, &usage, &uses),
                &shop.currency,
            ));
        }
    }
    Ok(inertia::render(
        "Catalogue",
        props! {
            items,
            families => FamilyResource::list(offers.families.all()),
            kinds,
            queues => QueueChoice::of_shop(shop.id).await?,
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
    let (name, now_ms) = (input.name.clone(), clock.wall_ms());
    if let Some(variants) = input.variants.clone() {
        let shared = (&input).into();
        let (kind, wanted) = (input.kind, variants.into());
        item_variants::create(owner.id, shop.id, kind, shared, wanted, now_ms).await?;
    } else {
        catalogue_items::create(owner.id, shop.id, input.into(), now_ms).await?;
    }
    inertia::flash("success", format!("{name} added."))?;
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

pub async fn destroy(
    Authenticated(owner): Authenticated<User>,
    catalogue_item: CatalogueItem,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Redirect> {
    let name = deleting::delete(owner.id, &catalogue_item, clock.wall_ms()).await?;
    inertia::flash("success", format!("{name} deleted."))?;
    Ok(redirect!(index, catalogue_item.shop_id))
}
