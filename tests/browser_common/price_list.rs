//! A price list long enough to scroll, for the tests of the pages and forms that show one.

use app::models::{CatalogueItem, Shop, StockEntry, User};
use laravel::str::Uuid;

/// `count` items called "Item 01" and on, every third a product with 24 on hand, each at 60.00.
pub async fn price_list(shop: Uuid, by: Uuid, count: usize) -> Vec<CatalogueItem> {
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let by = User::find(by).await.unwrap().expect("the user");
    let mut items = Vec::new();
    for i in 1..=count {
        let name = format!("Item {i:02}");
        let item = CatalogueItem::factory()
            .recycle(&shop)
            .state(move |item, _| item.name(name.clone()))
            .priced(6_000, by.id);
        let product = i % 3 == 0;
        let item = if product {
            item.product("sachet")
        } else {
            item
        };
        let item = item.create().await.unwrap();
        if product {
            StockEntry::factory()
                .recycle(&shop)
                .recycle(&item)
                .recycle(&by)
                .opening(24)
                .create()
                .await
                .unwrap();
        }
        items.push(item);
    }
    items
}

/// The button of `item` on the Price list, in a wide window.
pub fn item_button(item: &CatalogueItem, does: &str) -> String {
    super::button(
        &format!("[id=\"item-{}\"]", item.id),
        &format!("{does} {}", item.name),
    )
}

/// The button of the menu `item` has in a narrow window.
pub fn item_menu(item: &CatalogueItem) -> String {
    item_button(item, "Actions for")
}

/// A choice of the open menu.
pub fn menu_item(label: &str) -> String {
    format!(
        "[...document.querySelectorAll('[role=menuitem]')].find(e => e.textContent.trim() === {label:?})"
    )
}
