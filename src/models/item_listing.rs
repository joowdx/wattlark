//! What a shop has on its list now: the items on sale, and the products that only the shop uses (027).

use laravel::str::Uuid;

use super::{CatalogueItem, Families, ItemPrice, ItemWays, Shop};

impl CatalogueItem {
    /// The shop's active items with their current prices, by kind and then name, a variant
    /// under its item in the owner's order: what the counter sells.
    pub async fn on_sale(shop: Uuid) -> laravel::Result<Vec<(Self, ItemPrice)>> {
        let mut priced = Vec::new();
        for item in Self::on_list(shop, true).await? {
            if let Some(price) = item.current_price().await? {
                priced.push((item, price));
            }
        }
        Ok(priced)
    }

    /// The shop's active products that are Not sold, in the same order.
    pub async fn supplies(shop: Uuid) -> laravel::Result<Vec<Self>> {
        Self::on_list(shop, false).await
    }

    /// What is on sale, and after it the supplies, without a price.
    pub async fn on_sale_and_supplies(
        shop: Uuid,
    ) -> laravel::Result<Vec<(Self, Option<ItemPrice>)>> {
        let on_sale = Self::on_sale(shop).await?.into_iter();
        let on_sale = on_sale.map(|(item, price)| (item, Some(price)));
        let supplies = Self::supplies(shop).await?.into_iter();
        Ok(on_sale.chain(supplies.map(|item| (item, None))).collect())
    }

    async fn on_list(shop: Uuid, sold: bool) -> laravel::Result<Vec<Self>> {
        let items = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::active.eq(true));
        let mut items = items.get().await?;
        let ways = ItemWays::of(items.iter().map(|item| item.id)).await?;
        items.retain(|item| ways.now(item).is_sold() == sold);
        let families = Families::of(shop).await?;
        let kinds = Shop::find_or_fail(shop).await?.kinds();
        let kind = |item: &Self| kinds.iter().position(|kind| *kind == item.kind);
        items.sort_by_cached_key(|item| (kind(item), families.place(item)));
        Ok(items)
    }
}
