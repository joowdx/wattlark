use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Sale, User};

/// A photo taken of what a customer left, for a line of a sale or for one item of its package
/// (021). It is kept for good; its file is a [`ServicePhotoFile`].
#[model]
pub struct ServicePhoto {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub sale_line_id: Uuid,
    /// The part of the line that it shows; None for the line itself.
    pub sale_part_id: Option<Uuid>,
    /// From 1 to 5, in the order taken.
    pub position: i64,
    /// Of the large picture.
    pub sha256: String,
    /// As certain as the time of its sale.
    pub taken_ms: i64,

    #[belongs_to]
    pub sale: BelongsTo<Sale>,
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

    /// Every photo of `sales`, in the order taken.
    pub async fn of_sales(sales: impl IntoIterator<Item = Uuid>) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::sale_id.is_in(sales))
            .order_by(Self::position)
            .get()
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

    pub fn view_in_app(user: &User, photo: &ServicePhoto) -> Access {
        if user.shop_id == Some(photo.shop_id) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
