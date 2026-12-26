//! Stores the options of an item and their values, in the owner's order.

use laravel::model::{create, update};
use laravel::str::Uuid;

use super::Stored;
use super::wanted::{Wanted, WantedOption};
use crate::models::{Family, ItemOption, ItemOptionValue};

/// Two that change names or places would meet on the way, so all are set aside first. What is not
/// wanted any more stays so.
pub(super) async fn save(
    shop: Uuid,
    family: Uuid,
    before: Option<&Family>,
    wanted: &Wanted,
    now_ms: i64,
) -> laravel::Result<Stored> {
    if let Some(before) = before {
        set_aside(before, now_ms).await?;
    }
    let mut stored = Stored::new();
    for (place, option) in (1..).zip(&wanted.options) {
        let id = save_option(shop, family, place, option).await?;
        let mut values = Vec::new();
        for (place, value) in (1..).zip(&option.values) {
            values.push(save_value(shop, id, place, value.id, value.name.trim()).await?);
        }
        stored.push((id, values));
    }
    Ok(stored)
}

async fn set_aside(family: &Family, now_ms: i64) -> laravel::Result<()> {
    let options = family.options.iter().map(|option| option.option.id);
    let values = family.options.iter().flat_map(|option| &option.values);
    let values = values.map(|value| value.id);
    update!(ItemOptionValue::query().filter(ItemOptionValue::id.is_in(values)) {
        removed_ms: Some(now_ms),
    })
    .await?;
    update!(ItemOption::query().filter(ItemOption::id.is_in(options)) {
        removed_ms: Some(now_ms),
    })
    .await?;
    Ok(())
}

async fn save_option(
    shop: Uuid,
    family: Uuid,
    place: i64,
    option: &WantedOption,
) -> laravel::Result<Uuid> {
    let name = option.name.trim();
    let Some(id) = option.id else {
        let new = create!(ItemOption {
            shop_id: shop,
            family_id: family,
            name: name,
            place: place,
        });
        return Ok(new.await?.id);
    };
    update!(ItemOption::query().filter(ItemOption::id.eq(id)) {
        name: name.to_owned(),
        place: place,
        removed_ms: None,
    })
    .await?;
    Ok(id)
}

async fn save_value(
    shop: Uuid,
    option: Uuid,
    place: i64,
    value: Option<Uuid>,
    name: &str,
) -> laravel::Result<Uuid> {
    let Some(id) = value else {
        let new = create!(ItemOptionValue {
            shop_id: shop,
            option_id: option,
            name: name,
            place: place,
        });
        return Ok(new.await?.id);
    };
    update!(ItemOptionValue::query().filter(ItemOptionValue::id.eq(id)) {
        name: name.to_owned(),
        place: place,
        removed_ms: None,
    })
    .await?;
    Ok(id)
}
