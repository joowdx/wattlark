//! A price list long enough to scroll, for the tests of the pages and forms that show one.

use app::models::{CatalogueItem, Shop};
use laravel::str::Uuid;

/// `count` items called "Item 01" and on, every third a product, each at 60.00.
pub async fn price_list(shop: Uuid, by: Uuid, count: usize) -> Vec<CatalogueItem> {
    let shop = Shop::find(shop).await.unwrap().expect("the shop");
    let mut items = Vec::new();
    for i in 1..=count {
        let name = format!("Item {i:02}");
        let item = CatalogueItem::factory()
            .recycle(&shop)
            .state(move |item, _| item.name(name.clone()))
            .priced(6_000, by);
        let item = if i % 3 == 0 {
            item.product("sachet")
        } else {
            item
        };
        items.push(item.create().await.unwrap());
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
