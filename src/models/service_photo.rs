use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, HasOne, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{Sale, User};

/// A photo taken of one item that a customer left, of a line of a sale or of a part of its package
/// (021). It is kept for good; its file is a [`ServicePhotoFile`].
#[model]
pub struct ServicePhoto {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub sale_line_id: Uuid,
    /// The part of the line that it shows; None for the line itself.
    pub sale_part_id: Option<Uuid>,
    /// Which of the items sold there, from 1; in a package they are counted over all of its line.
    pub piece: i64,
    /// From 1 to 5, in the order taken.
    pub position: i64,
    /// Of the large picture.
    pub sha256: String,
    /// As certain as the time of its sale or its change.
    pub taken_ms: i64,
    /// What brought it; None when it came with the sale.
    pub change_id: Option<Uuid>,

    #[belongs_to]
    pub sale: BelongsTo<Sale>,
    #[has_one(foreign_key = "removed_photo_id")]
    pub removal: HasOne<Option<ServicePhotoChange>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PhotoChange {
    Added,
    Replaced,
    Removed,
}

/// A photo that was added, replaced or removed after the sale. Never changed or deleted.
#[model]
pub struct ServicePhotoChange {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub order_id: Uuid,
    pub sale_id: Uuid,
    pub sale_line_id: Uuid,
    pub sale_part_id: Option<Uuid>,
    pub piece: i64,
    pub change: PhotoChange,
    /// The photo that went, which stands no longer.
    pub removed_photo_id: Option<Uuid>,
    pub user_id: Uuid,
    /// None from the web.
    pub phone_id: Option<Uuid>,
    /// When it was made.
    pub ts_ms: i64,
    /// When the server got it.
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub submit_key: String,
}

/// The two sizes of a photo that arrived, on the disk `service-photos`. The files are erased 30 days
/// after the sale is settled; this row stays.
#[model]
pub struct ServicePhotoFile {
    #[key]
    pub photo_id: Uuid,
    pub shop_id: Uuid,
    /// The size of the large one.
    pub bytes: i64,
    pub small_bytes: i64,
    pub arrived_ms: i64,
    pub erased_ms: Option<i64>,
}

/// What became of a photo's file, found out when asked (021 data-model.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ServicePhotoState {
    /// Still on the tablet.
    Waiting,
    /// It did not arrive, and its tablet is no longer in use.
    Never,
    /// The one taken for the sale.
    Here,
    /// It is not the file that arrived.
    Changed,
    /// It arrived, but its file is gone.
    Missing,
    /// Its time is over.
    Erased,
}

impl ServicePhoto {
    /// Where the large picture is on its disk.
    pub fn path(&self) -> String {
        format!("{}/{}.jpg", self.shop_id, self.id)
    }

    pub fn small_path(&self) -> String {
        format!("{}/{}-small.jpg", self.shop_id, self.id)
    }

    /// It was not replaced or removed since.
    pub fn stands() -> Condition {
        !Self::removal.exists()
    }

    /// Every photo of `sales`, also those that no longer stand, by single item and in the order taken.
    pub async fn of_sales(sales: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::sale_id.is_in(sales))
            .order_by(Self::piece)
            .order_by(Self::position)
            .get()
            .await
    }

    /// The photos of `sales` that stand, in the same order.
    pub async fn standing_of(sales: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::sale_id.is_in(sales))
            .filter(Self::stands())
            .order_by(Self::piece)
            .order_by(Self::position)
            .get()
            .await
    }
}

impl ServicePhotoChange {
    pub async fn recorded_on(phone: Uuid, key: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::phone_id.eq(phone))
            .filter(Self::submit_key.eq(key.to_owned()))
            .first()
            .await
    }

    /// The change stored under `key` in `shop`, from a tablet or the web.
    pub async fn known(shop: Uuid, key: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::submit_key.eq(key.to_owned()))
            .first()
            .await
    }
}

/// On the web only the owner sees the photos. In the app every attendant of the shop does.
pub struct ServicePhotoPolicy;

#[policy]
impl ServicePhotoPolicy {
    pub fn view(user: &User, _photo: &ServicePhoto) -> Access {
        if user.is_owner() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    /// One that no longer stands is only for the owner.
    pub async fn view_in_app(user: &User, photo: &ServicePhoto) -> laravel::Result<Access> {
        let stands = ServicePhoto::query()
            .filter(ServicePhoto::id.eq(photo.id))
            .filter(ServicePhoto::stands());
        let shown = user.shop_id == Some(photo.shop_id) && stands.exists().await?;
        Ok(if shown {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}
