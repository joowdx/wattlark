use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::Shop;
use crate::support::sha256_hex;
use crate::support::shop_picture::PictureKind;

/// The picture an owner gave a shop; a shop without one has no row (020 data-model.md).
#[model]
pub struct ShopIcon {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub kind: IconKind,
    pub background: IconBackground,
    /// What the site shows.
    pub picture: Vec<u8>,
    /// What the attendant app shows, when it cannot show `picture`.
    pub app_picture: Option<Vec<u8>>,
    /// Which picture this is; a part of its address.
    pub version: String,
    /// When this picture was set.
    pub set_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

/// What `picture` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IconKind {
    Svg,
    Webp,
}

impl IconKind {
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Svg => "image/svg+xml",
            Self::Webp => "image/webp",
        }
    }
}

impl From<PictureKind> for IconKind {
    fn from(kind: PictureKind) -> Self {
        match kind {
            PictureKind::Svg => Self::Svg,
            PictureKind::Webp => Self::Webp,
        }
    }
}

/// What the icon stands on, wherever it is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IconBackground {
    #[default]
    White,
    Black,
    Transparent,
}

impl ShopIcon {
    /// The icon of `shop`, if `version` is still the one it has.
    pub async fn at(shop: Uuid, version: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::version.eq(version.to_owned()))
            .first()
            .await
    }

    pub fn version_of(picture: &[u8]) -> String {
        sha256_hex(picture)[..16].to_owned()
    }

    /// The WebP that the attendant app shows.
    pub fn into_app_picture(self) -> Vec<u8> {
        self.app_picture.unwrap_or(self.picture)
    }
}

/// Which icon a shop has, read without its pictures.
#[derive(Clone, Debug, db::FromRow)]
pub struct IconMark {
    pub shop_id: Uuid,
    pub version: String,
    pub background: IconBackground,
}

impl IconMark {
    pub async fn of(shop: Uuid) -> laravel::Result<Option<Self>> {
        Ok(Self::of_shops([shop]).await?.remove(&shop))
    }

    /// The icons of `shops`, by the shop.
    pub async fn of_shops(
        shops: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let marks = db::table("shop_icons")
            .select(["shop_id", "version", "background"])
            .filter(col("shop_id").is_in(shops))
            .get::<Self>()
            .await?;
        Ok(marks.into_iter().map(|mark| (mark.shop_id, mark)).collect())
    }
}

#[factory(ShopIcon)]
pub struct ShopIconFactory;

impl ShopIconFactory {
    /// A WebP by its name only, so tests that look at the picture save a real one.
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ShopIcon> {
        let picture = format!("webp {}", laravel::str::random(20)).into_bytes();
        create!(ShopIcon {
            shop: Shop::factory(),
            kind: IconKind::Webp,
            background: IconBackground::White,
            version: ShopIcon::version_of(&picture),
            picture: picture,
            set_ms: crate::support::now_ms(),
        })
    }

    /// An SVG, with its picture for the app.
    #[must_use]
    pub fn drawing(self) -> Self {
        self.state(|icon, _| {
            let picture = format!("<svg><!--{}--></svg>", laravel::str::random(20)).into_bytes();
            icon.kind(IconKind::Svg)
                .version(ShopIcon::version_of(&picture))
                .picture(picture)
                .app_picture(b"webp of a drawing".to_vec())
        })
    }
}
