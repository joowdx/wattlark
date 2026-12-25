//! Which icon and colour an item may have (016 FR-004 to FR-008), and what it gets when the owner
//! chose none.

use laravel::str::Uuid;

use super::Refusal;
use crate::models::{CatalogueItem, ItemKind, item_picture};

/// Refuses an icon or colour that an item of `kind` cannot have. None is no choice.
pub fn check(kind: ItemKind, icon: Option<&str>, colour: Option<i64>) -> laravel::Result<()> {
    let icons = item_picture::icons(kind);
    if icons.is_empty() {
        let sent = icon.map(|_| "icon").or(colour.map(|_| "colour"));
        return sent.map_or(Ok(()), |field| {
            Err(Refusal::invalid(
                field,
                "A washer or dryer item has the machine's picture.",
            ))
        });
    }
    if let Some(icon) = icon.filter(|icon| icons.iter().all(|(key, _)| key != icon)) {
        let is_of = |kind| {
            item_picture::icons(kind)
                .iter()
                .any(|(key, _)| *key == icon)
        };
        let message = if is_of(ItemKind::Service) {
            "This icon is for services."
        } else if is_of(ItemKind::Product) {
            "This icon is for products."
        } else {
            "Choose one of the icons shown."
        };
        return Err(Refusal::invalid("icon", message));
    }
    if colour.is_some_and(|colour| item_picture::colour_name(colour).is_none()) {
        return Err(Refusal::invalid(
            "colour",
            "Choose one of the colors shown.",
        ));
    }
    Ok(())
}

/// The colour of a new item of `kind` nobody chose one for.
pub async fn starting_colour(shop: Uuid, kind: ItemKind) -> laravel::Result<Option<i64>> {
    Ok(match kind {
        ItemKind::Service => Some(item_picture::TEAL),
        ItemKind::Product | ItemKind::Package => Some(suggested_colour(shop).await?),
        ItemKind::Washer | ItemKind::Dryer => None,
    })
}

/// The colour the fewest of the shop's products have, retired ones included; of several, the
/// lowest number. Teal is left to services.
pub async fn suggested_colour(shop: Uuid) -> laravel::Result<i64> {
    let products = CatalogueItem::query()
        .filter(CatalogueItem::shop_id.eq(shop))
        .filter(CatalogueItem::kind.eq(ItemKind::Product))
        .get()
        .await?;
    let used = |colour: i64| products.iter().filter(|p| p.colour == Some(colour)).count();
    Ok((0..item_picture::TEAL)
        .min_by_key(|colour| used(*colour))
        .expect("there are colours besides teal"))
}
