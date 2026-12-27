//! The whole of an item with variants, or of one that gets them (025 US1, US4).

use laravel::inertia;
use laravel::prelude::*;

use super::catalogue_items::index;
use crate::actions::item_variants;
use crate::http::requests::item_variants::UpdateVariants;
use crate::models::{CatalogueItem, Families, User};
use crate::services::Clock;

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    catalogue_item: CatalogueItem,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateVariants>,
) -> laravel::Result<Redirect> {
    let changes = input.changes();
    let sent = changes.shared.name.clone();
    let families = Families::of(catalogue_item.shop_id).await?;
    let family = families.family(&catalogue_item);
    let name = sent.unwrap_or_else(|| {
        family.map_or(catalogue_item.name.clone(), |family| {
            family.item.name.clone()
        })
    });
    item_variants::update(owner.id, &catalogue_item, changes, clock.wall_ms()).await?;
    inertia::flash("success", format!("{name} saved."))?;
    Ok(redirect!(index, catalogue_item.shop_id))
}
