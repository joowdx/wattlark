//! The icon of a shop, changed with its other settings (020 data-model.md "Changes").

use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;

use super::Refusal;
use crate::models::{IconBackground, IconKind, IconMark, ShopIcon};
use crate::support::shop_picture::{self, ShopPicture};

/// What an owner does to the icon of a shop in one save.
#[derive(Debug, Clone, Default)]
pub struct IconChange {
    pub picture: PictureChange,
    /// None keeps the present one, which is White at first.
    pub background: Option<IconBackground>,
}

#[derive(Debug, Clone, Default)]
pub enum PictureChange {
    #[default]
    Keep,
    Remove,
    Set(NewPicture),
}

/// A picture ready to be kept, made before anything is written.
#[derive(Debug, Clone)]
pub struct NewPicture {
    made: ShopPicture,
    version: String,
    set_ms: i64,
}

impl NewPicture {
    /// The light picture of an uploaded `file`; one that cannot be used is refused on `icon`.
    pub async fn make(file: Vec<u8>, now_ms: i64) -> laravel::Result<Self> {
        let made = shop_picture::make(file)
            .await
            .map_err(|refusal| Refusal::invalid("icon", refusal.to_string()))?;
        Ok(Self {
            version: ShopIcon::version_of(&made.picture),
            made,
            set_ms: now_ms,
        })
    }

    async fn keep(&self, shop: Uuid, background: IconBackground) -> laravel::Result<()> {
        remove(shop).await?;
        create!(ShopIcon {
            shop_id: shop,
            kind: IconKind::from(self.made.kind),
            background: background,
            picture: &self.made.picture,
            app_picture: self.made.app_picture.as_deref(),
            version: &self.version,
            set_ms: self.set_ms,
        })
        .await?;
        Ok(())
    }
}

/// What the change history says was done to the icon.
#[derive(Default)]
pub(super) struct IconWords {
    pub icon: Option<&'static str>,
    pub background: Option<IconBackground>,
}

/// Changes the icon of `shop`, inside the transaction of its settings.
pub(super) async fn apply(shop: Uuid, change: &IconChange) -> laravel::Result<IconWords> {
    let before = IconMark::of(shop).await?;
    let stood_on = before.as_ref().map(|icon| icon.background);
    let stands_on = change.background.or(stood_on).unwrap_or_default();
    let icon = match (&change.picture, before) {
        (PictureChange::Keep | PictureChange::Remove, None) => return Ok(IconWords::default()),
        (PictureChange::Remove, Some(_)) => {
            remove(shop).await?;
            return Ok(IconWords {
                icon: Some("removed"),
                background: None,
            });
        }
        (PictureChange::Set(new), None) => {
            new.keep(shop, stands_on).await?;
            Some("added")
        }
        (PictureChange::Set(new), Some(old)) if new.version != old.version => {
            new.keep(shop, stands_on).await?;
            Some("changed")
        }
        (PictureChange::Set(_) | PictureChange::Keep, Some(_)) => {
            update!(ShopIcon::query().filter(ShopIcon::shop_id.eq(shop)) {
                background: stands_on,
            })
            .await?;
            None
        }
    };
    Ok(IconWords {
        icon,
        background: (stands_on != stood_on.unwrap_or_default()).then_some(stands_on),
    })
}

async fn remove(shop: Uuid) -> laravel::Result<()> {
    ShopIcon::query()
        .filter(ShopIcon::shop_id.eq(shop))
        .delete()
        .await?;
    Ok(())
}

/// A disk without room for a new picture is a refusal on `icon`: the save has been undone.
pub(super) fn or_disk_full(change: &IconChange, error: laravel::Error) -> laravel::Error {
    if matches!(change.picture, PictureChange::Set(_)) && is_disk_full(&error) {
        return Refusal::invalid(
            "icon",
            "The picture could not be kept: the server's disk is full. The icon is as it was.",
        );
    }
    error
}

fn is_disk_full(error: &laravel::Error) -> bool {
    const SQLITE_FULL: &str = "13";
    const POSTGRES_DISK_FULL: &str = "53100";
    matches!(
        error.downcast_ref::<db::sqlx::Error>(),
        Some(db::sqlx::Error::Database(e))
            if matches!(e.code().as_deref(), Some(SQLITE_FULL | POSTGRES_DISK_FULL))
    )
}
