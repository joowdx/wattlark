//! One change of one photo from the owner's queue (021 contracts/owner-web.md; data-model.md
//! `service_photo_changes.submit_key`).

use crate::actions::photo_changes::{AddedPhoto, NewPhotoChange};
use crate::models::OrderPolicy;

#[laravel::input]
#[validate(authorize(OrderPolicy::work, route("order")))]
pub struct StoreOrderPhoto {
    #[validate(required, min_length(16), max_length(64))]
    pub submit_key: String,
    #[validate(required, min_value(1))]
    pub line: i64,
    /// Only for an item in a package.
    #[validate(min_value(1))]
    pub part: Option<i64>,
    #[validate(required, min_value(1))]
    pub piece: i64,
    /// The fingerprint of the photo that goes.
    #[validate(regex(r"\A[0-9a-f]{64}\z"))]
    pub removes: Option<String>,
    /// The fingerprint of a draft (`smaller_photos`).
    #[validate(regex(r"\A[0-9a-f]{64}\z"))]
    pub adds: Option<String>,
}

impl From<StoreOrderPhoto> for NewPhotoChange {
    /// A photo from a file has the time of the change.
    fn from(input: StoreOrderPhoto) -> Self {
        let added = |sha256| AddedPhoto {
            sha256,
            before_ms: 0,
        };
        Self {
            submit_key: input.submit_key,
            line: input.line,
            part: input.part,
            piece: input.piece,
            removes: input.removes,
            adds: input.adds.map(added),
        }
    }
}
