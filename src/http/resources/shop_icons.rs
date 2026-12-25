//! What a page and the attendant app are told of a shop's own icon: which one, never its picture
//! (020 data-model.md).

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{IconBackground, IconMark, Shop};

/// The icon of a shop on a page.
#[derive(Debug, Clone, Serialize)]
pub struct ShopIconResource {
    pub url: String,
    pub background: IconBackground,
}

impl From<&IconMark> for ShopIconResource {
    fn from(icon: &IconMark) -> Self {
        Self {
            url: format!("/shops/{}/icon/{}", icon.shop_id, icon.version),
            background: icon.background,
        }
    }
}

/// The shop that the sign-in page greets with.
#[derive(Debug, Serialize)]
pub struct SignInShop {
    pub name: String,
    pub icon: Option<ShopIconResource>,
}

impl SignInShop {
    /// The only shop of the server. A guest is not told the names of several.
    pub async fn only() -> laravel::Result<Option<Self>> {
        let mut shops = Shop::query().limit(2).get().await?;
        let (Some(shop), true) = (shops.pop(), shops.is_empty()) else {
            return Ok(None);
        };
        Ok(Some(Self {
            icon: IconMark::of(shop.id).await?.as_ref().map(Into::into),
            name: shop.name,
        }))
    }
}

/// `shop_icon` of `GET /catalogue`; the app asks for a version it does not have.
#[derive(Debug, Serialize)]
pub struct AppShopIcon {
    pub version: String,
    pub background: IconBackground,
}

impl AppShopIcon {
    pub async fn of(shop: Uuid) -> laravel::Result<Option<Self>> {
        let icon = IconMark::of(shop).await?;
        Ok(icon.map(|icon| Self {
            version: icon.version,
            background: icon.background,
        }))
    }
}
